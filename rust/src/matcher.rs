use crate::{cli::Args, types::ParsedLine};

pub fn match_line(l: &ParsedLine, args: &Args) -> bool {
    args.status_min.is_none_or(|min| l.status >= min)
        && args.status_max.is_none_or(|max| l.status <= max)
        && args.method.is_none_or(|m| l.method == m)
        && args
            .path_prefix
            .as_deref()
            .is_none_or(|p| l.path.starts_with(p))
        && args
            .min_duration
            .is_none_or(|min_duration| l.response_time_ms >= min_duration)
}

#[cfg(test)]
mod match_line_tests {
    use super::match_line;
    use crate::{cli::Args, test_helpers::LogLine, types::HttpVerb};

    #[test]
    fn match_multi_filter() {
        let line = LogLine::default();
        let args = Args {
            status_min: Some(200),
            status_max: Some(201),
            method: Some(HttpVerb::Get),
            path_prefix: Some("/api".into()),
            min_duration: Some(1.1),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args));
    }

    #[test]
    fn no_match_multi_filter() {
        let line = LogLine::default();
        let args = Args {
            status_min: Some(200),
            status_max: Some(201),
            method: Some(HttpVerb::Get),
            path_prefix: Some("/api".into()),
            min_duration: Some(1.5),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &args));
    }

    #[test]
    fn match_status_min() {
        let line = LogLine::default();
        let args = Args {
            status_min: Some(200),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn no_match_status_min() {
        let line = LogLine::default();
        let args = Args {
            status_min: Some(201),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn match_status_max() {
        let line = LogLine::default();
        let args = Args {
            status_max: Some(201),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn no_match_status_max() {
        let line = LogLine::default();
        let args = Args {
            status_max: Some(199),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn match_method() {
        let line = LogLine::default();
        let args = Args {
            method: Some(HttpVerb::Get),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn no_match_method() {
        let line = LogLine::default();
        let args = Args {
            method: Some(HttpVerb::Post),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn match_path_prefix() {
        let line = LogLine::default();
        let args = Args {
            path_prefix: Some("/api".into()),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn match_path_prefix_full() {
        let line = LogLine::default();
        let args = Args {
            path_prefix: Some("/api/v1/health".into()),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn no_match_path_prefix() {
        let line = LogLine::default();
        let args = Args {
            path_prefix: Some("/assets".into()),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn match_min_duration() {
        let line = LogLine::default();
        let args = Args {
            min_duration: Some(1.2),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &args))
    }

    #[test]
    fn no_match_min_duration() {
        let line = LogLine::default();
        let args = Args {
            min_duration: Some(1.3),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &args))
    }
}
