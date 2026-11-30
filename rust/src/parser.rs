use crate::types::{HttpVerb, ParsedLine, RawParsedLine};
use regex::Regex;
use std::{net::IpAddr, sync::LazyLock};

static LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        // start of line
        r#"^"#,
        // ip
        r#"(?P<remote_addr>[A-Za-z0-9.:%]+)"#,
        // extra
        r#" - - \["#,
        // timestamp
        r#"(?P<timestamp>[\w/: +TZ.-]+)"#,
        // extra
        r#"\] ""#,
        // method
        r#"(?P<method>[A-Z]{3,7})"#,
        // extra
        r#" "#,
        // path
        r#"(?P<path>[\w\p{L}/.?=%&@:#\[\]@!$'\(\)*+,;~\|-]+)"#,
        // extra
        r#" "#,
        // protocol
        r#"(?P<protocol>[A-Z0-9./]+)"#,
        // extra
        r#"" "#,
        // status
        r#"(?P<status>\d{3})"#,
        // extra
        r#" "#,
        // bytes
        r#"(?P<bytes_sent>\d+)"#,
        // extra
        r#" "#,
        // response time
        r#"(?P<response_time_ms>[\d.e+-]+)"#,
        // extra
        r#" ""#,
        // user agent
        r#"(?P<user_agent>.*)"#,
        // extra
        r#"""#,
        // end of line
        r#"$"#,
    ))
    .expect("invalid log line regex")
});

const REMOTE_ADDR_IDX: usize = 1;
const TIMESTAMP_IDX: usize = 2;
const METHOD_IDX: usize = 3;
const PATH_IDX: usize = 4;
const PROTOCOL_IDX: usize = 5;
const STATUS_IDX: usize = 6;
const BYTES_SENT_IDX: usize = 7;
const RESPONSE_TIME_IDX: usize = 8;
const USER_AGENT_IDX: usize = 9;

pub fn parse_line<'a>(line: &'a str) -> Result<RawParsedLine<'a>, String> {
    let caps = LINE_RE
        .captures(line)
        .ok_or_else(|| "failed to parse line".to_owned())?;
    Ok(RawParsedLine {
        remote_address: caps
            .get(REMOTE_ADDR_IDX)
            .expect("remote address capture group missing")
            .as_str(),
        timestamp: caps
            .get(TIMESTAMP_IDX)
            .expect("timestamp capture group missing")
            .as_str(),
        method: caps
            .get(METHOD_IDX)
            .expect("method capture group missing")
            .as_str(),
        path: caps
            .get(PATH_IDX)
            .expect("path capture group missing")
            .as_str(),
        protocol: caps
            .get(PROTOCOL_IDX)
            .expect("protocol capture group missing")
            .as_str(),
        status: caps
            .get(STATUS_IDX)
            .expect("status capture group missing")
            .as_str(),
        bytes_sent: caps
            .get(BYTES_SENT_IDX)
            .expect("bytes sent capture group missing")
            .as_str(),
        response_time_ms: caps
            .get(RESPONSE_TIME_IDX)
            .expect("response time capture group missing")
            .as_str(),
        user_agent: caps
            .get(USER_AGENT_IDX)
            .expect("user agent capture group missing")
            .as_str(),
    })
}

pub fn validate_line<'a>(l: &RawParsedLine<'a>) -> Result<ParsedLine<'a>, String> {
    // Validate remote address
    if l.remote_address.parse::<IpAddr>().is_err() {
        return Err(format!("invalid remote address: {}", l.remote_address));
    };

    // Validate method
    let method = l
        .method
        .parse::<HttpVerb>()
        .map_err(|_| format!("invalid method: {}", l.method))?;

    // Cut query string from path
    let path = l.path.split_once('?').map_or(l.path, |(head, _)| head);

    // Validate status
    let status = l
        .status
        .parse()
        .map_err(|_| format!("invalid status: {}", l.status))?;

    if !(100..=599).contains(&status) {
        return Err(format!("invalid status: {status}"));
    }

    // Validate bytes sent
    let bytes_sent = l
        .bytes_sent
        .parse::<usize>()
        .map_err(|_| format!("invalid bytes sent: {}", l.bytes_sent))?;

    // Validate response time
    let response_time_ms = l
        .response_time_ms
        .parse::<f64>()
        .map_err(|_| format!("invalid response time: {}", l.response_time_ms))?;

    if response_time_ms < 0.0 || !response_time_ms.is_finite() {
        return Err(format!("invalid response time: {}", l.response_time_ms));
    }

    Ok(ParsedLine {
        remote_address: l.remote_address,
        timestamp: l.timestamp,
        method,
        path,
        protocol: l.protocol,
        status,
        bytes_sent,
        response_time_ms,
        user_agent: l.user_agent,
    })
}

#[cfg(test)]
mod parse_line_tests {
    use super::parse_line;
    use crate::test_helpers::LogLine;

    #[test]
    fn extracts_all_fields() {
        let line = LogLine::default();
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();

        assert_eq!(r.remote_address, line.remote_address);
        assert_eq!(r.timestamp, line.timestamp);
        assert_eq!(r.method, line.method);
        assert_eq!(r.path, line.path);
        assert_eq!(r.protocol, line.protocol);
        assert_eq!(r.status, line.status);
        assert_eq!(r.bytes_sent, line.bytes_sent);
        assert_eq!(r.response_time_ms, line.response_time_ms);
        assert_eq!(r.user_agent, line.user_agent);
    }

    #[test]
    fn preserves_spaces_in_user_agent() {
        let line = LogLine {
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.user_agent, line.user_agent)
    }

    #[test]
    fn accepts_zero_bytes() {
        let line = LogLine {
            bytes_sent: "0",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.bytes_sent, line.bytes_sent)
    }

    #[test]
    fn accepts_large_byte_counts() {
        let line = LogLine {
            bytes_sent: "1000000000000",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.bytes_sent, line.bytes_sent);
    }

    #[test]
    fn accepts_http_3() {
        let line = LogLine {
            protocol: "HTTP/3",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.protocol, line.protocol)
    }

    #[test]
    fn reject_obvious_malform_blank() {
        let err = parse_line("").unwrap_err();
        assert_eq!(err, "failed to parse line".to_owned())
    }

    #[test]
    fn reject_obvious_malform_text() {
        let err = parse_line("this is not a log line").unwrap_err();
        assert_eq!(err, "failed to parse line".to_owned())
    }

    #[test]
    fn reject_obvious_malform_truncated() {
        let err = parse_line("10.0.0.1 - - [06/Nov/2026:08:12:01 +0000]").unwrap_err();
        assert_eq!(err, "failed to parse line".to_owned())
    }

    #[test]
    fn reject_obvious_malform_truncated_user_agent() {
        let err = parse_line(
            r#"10.0.0.1 - - [06/Nov/2026:08:12:01 +0000] "GET / HTTP/1.1" 200 42 1.2 "Go"#,
        )
        .unwrap_err();
        assert_eq!(err, "failed to parse line".to_owned())
    }

    #[test]
    fn accepts_ipv6() {
        let line = LogLine {
            remote_address: "2001:db8::1",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.remote_address, line.remote_address)
    }

    #[test]
    fn accepts_ipv6_ipv4_mapped() {
        let line = LogLine {
            remote_address: "::ffff:192.168.1.1",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.remote_address, line.remote_address)
    }

    #[test]
    fn accepts_ipv6_zone_scoped() {
        let line = LogLine {
            remote_address: "fe80::1%eth0",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.remote_address, line.remote_address)
    }

    #[test]
    fn accepts_simple_query_string() {
        let line = LogLine {
            path: "/api/v1/items?page=2",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.path, line.path)
    }

    #[test]
    fn accepts_complex_query_string() {
        let line = LogLine {
            path: "/api/v1/items?page=2&foo=bar&user=@me&~group=|bar",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.path, line.path)
    }

    #[test]
    fn accepts_common_url_chars_dash() {
        let line = LogLine {
            path: "/files/hello-world",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.path, line.path)
    }

    #[test]
    fn accepts_common_url_chars_url_encode() {
        let line = LogLine {
            path: "/files/a%20b.txt",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.path, line.path)
    }

    #[test]
    fn accepts_iso_like_timestamps() {
        let line = LogLine {
            timestamp: "2026-11-15T08:08:19.12345Z",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.timestamp, line.timestamp)
    }

    #[test]
    fn accepts_empty_quote_user_aqgent() {
        let line = LogLine {
            user_agent: "",
            ..Default::default()
        };
        let line_str = line.as_string();
        let r = parse_line(&line_str).unwrap();
        assert_eq!(r.user_agent, line.user_agent)
    }
}

#[cfg(test)]
mod validate_line_tests {
    use crate::{parser::validate_line, test_helpers::LogLine};

    #[test]
    fn accepts_valid_line() {
        let line = LogLine::default();
        let r = validate_line(&line.as_raw_parsed()).unwrap();
        let want = line.as_parsed();

        assert_eq!(r.remote_address, want.remote_address);
        assert_eq!(r.timestamp, want.timestamp);
        assert_eq!(r.method, want.method);
        assert_eq!(r.path, want.path);
        assert_eq!(r.protocol, want.protocol);
        assert_eq!(r.status, want.status);
        assert_eq!(r.bytes_sent, want.bytes_sent);
        assert_eq!(r.response_time_ms, want.response_time_ms);
        assert_eq!(r.user_agent, want.user_agent);
    }

    #[test]
    fn invalid_ipv4_all_octets() {
        let line = LogLine {
            remote_address: "999.999.999.999",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid remote address"))
    }

    #[test]
    fn invalid_ipv4_one_octet() {
        let line = LogLine {
            remote_address: "256.1.1.1",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid remote address"))
    }

    #[test]
    fn invalid_status_not_int() {
        let line = LogLine {
            status: "20x",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid status"))
    }

    #[test]
    fn invalid_status_too_small() {
        let line = LogLine {
            status: "99",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid status"))
    }

    #[test]
    fn invalid_status_too_big() {
        let line = LogLine {
            status: "999",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid status"))
    }

    #[test]
    fn invalid_bytes_sent_negative() {
        let line = LogLine {
            bytes_sent: "-1",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid bytes sent"))
    }

    #[test]
    fn invalid_response_time_word() {
        let line = LogLine {
            response_time_ms: "slow",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid response time"))
    }

    #[test]
    fn invalid_response_time_semver() {
        let line = LogLine {
            response_time_ms: "1.2.3",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid response time"))
    }

    #[test]
    fn invalid_response_time_negative() {
        let line = LogLine {
            response_time_ms: "-1.1",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid response time"))
    }

    #[test]
    fn invalid_method() {
        let line = LogLine {
            method: "FLY",
            ..Default::default()
        };
        let err = validate_line(&line.as_raw_parsed()).unwrap_err();

        assert!(err.contains("invalid method"))
    }

    #[test]
    fn query_string_is_stripped_from_path() {
        let line = LogLine {
            path: "/foo/bar?baz=spam",
            ..Default::default()
        };
        let r = validate_line(&line.as_raw_parsed()).unwrap();

        assert_eq!(r.path, "/foo/bar")
    }
}
