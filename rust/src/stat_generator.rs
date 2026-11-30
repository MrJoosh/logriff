use crate::cli::Args;
use crate::matcher::match_line;
use crate::parser::{parse_line, validate_line};
use crate::types::{Filters, ParseError, Stats};
use std::fs::File;
use std::io::stdin;
use std::io::BufRead;
use std::io::BufReader;

pub fn generate_stats_from_path(path: &str, args: &Args) -> Result<Stats, ParseError> {
    match path {
        "-" => generate_stats(stdin().lock(), args),
        path => generate_stats(BufReader::new(File::open(path)?), args),
    }
}

pub fn generate_stats<R: BufRead>(mut reader: R, args: &Args) -> Result<Stats, ParseError> {
    let mut stats: Stats = Stats::default();
    let mut line: String = String::new();
    let filters = Filters::from(args);
    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line)?;
        if bytes_read == 0 {
            break;
        }
        stats.lines += 1;

        let line = line.trim_end_matches(['\r', '\n']);
        let parsed_raw = match parse_line(line) {
            Ok(parsed_raw) => parsed_raw,
            Err(err) => {
                if args.strict {
                    return Err(ParseError::Strict {
                        line: stats.lines,
                        message: err.to_string(),
                    });
                }
                stats.error += 1;
                continue;
            }
        };
        let parsed = match validate_line(&parsed_raw) {
            Ok(parsed) => parsed,
            Err(err) => {
                if args.strict {
                    return Err(ParseError::Strict {
                        line: stats.lines,
                        message: err.to_string(),
                    });
                }
                stats.error += 1;
                continue;
            }
        };
        if !match_line(&parsed, &filters) {
            continue;
        }
        stats.matched += 1;
        stats.bytes_volume += parsed.bytes_sent;
        stats.response_times.push(parsed.response_time_ms);
        *stats.status_codes.entry(parsed.status).or_default() += 1;
        match stats.route_distribution.get_mut(parsed.path) {
            Some(count) => *count += 1,
            None => {
                stats.route_distribution.insert(parsed.path.to_owned(), 1);
            }
        }
    }

    Ok(stats)
}

#[cfg(test)]
mod test_generate_stats {
    use std::io::Cursor;

    use crate::{cli::Args, test_helpers::LogLine};

    use super::generate_stats;

    #[test]
    fn counts_total_matched_and_errors_without_aborting() {
        let input = format!("not a log\n{}\n", LogLine::default().as_string());
        let stats = generate_stats(Cursor::new(input), &Args::default()).unwrap();
        assert_eq!((stats.lines, stats.matched, stats.error), (2, 1, 1));
    }

    #[test]
    fn strict_stops_at_first_bad_line_with_line_number() {
        let input = format!("{}\nnot a log\n", LogLine::default().as_string());
        let err = generate_stats(
            Cursor::new(input),
            &Args {
                strict: true,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(
            err,
            crate::types::ParseError::Strict { line: 2, .. }
        ));
    }

    #[test]
    fn filters_change_matched_not_total() {
        let input = LogLine::default().as_string();
        let args = Args {
            status_min: Some(500),
            ..Default::default()
        };
        let stats = generate_stats(Cursor::new(input), &args).unwrap();
        assert_eq!((stats.lines, stats.matched), (1, 0));
    }

    #[test]
    fn leading_whitespace_malformed_crlf_accepted() {
        let good = format!("{}\r\n", LogLine::default().as_string());
        let stats = generate_stats(Cursor::new(good), &Args::default()).unwrap();
        assert_eq!(stats.matched, 1);

        let bad = format!(" {}\n", LogLine::default().as_string());
        let stats = generate_stats(Cursor::new(bad), &Args::default()).unwrap();
        assert_eq!((stats.lines, stats.error), (1, 1))
    }

    #[test]
    fn two_paths_with_different_query_strings_increment_same_path() {
        let lines = format!(
            "{}\n{}\n",
            LogLine {
                path: "/foo/bar?baz=spam",
                ..Default::default()
            }
            .as_string(),
            LogLine {
                path: "/foo/bar?baz=eggs",
                ..Default::default()
            }
            .as_string()
        );
        let stats = generate_stats(Cursor::new(lines), &Args::default()).unwrap();
        assert_eq!(stats.route_distribution.get("/foo/bar"), Some(&2))
    }
}
