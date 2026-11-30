use crate::types::{Filters, ParsedLine};

pub fn match_line(l: &ParsedLine, filters: &Filters) -> bool {
    filters.status_min.is_none_or(|min| l.status >= min)
        && filters.status_max.is_none_or(|max| l.status <= max)
        && filters.method.is_none_or(|m| l.method == m)
        && filters
            .path_prefix
            .as_deref()
            .is_none_or(|p| l.path.starts_with(p))
        && filters
            .min_duration
            .is_none_or(|min_duration| l.response_time_ms >= min_duration)
}

#[cfg(test)]
mod match_line_tests {
    use super::match_line;
    use crate::{
        test_helpers::LogLine,
        types::{Filters, HttpVerb},
    };

    #[test]
    fn match_multi_filter() {
        let line = LogLine::default();
        let filters = Filters {
            status_min: Some(200),
            status_max: Some(201),
            method: Some(HttpVerb::Get),
            path_prefix: Some("/api".into()),
            min_duration: Some(1.1),
        };
        assert!(match_line(&line.as_parsed(), &filters));
    }

    #[test]
    fn no_match_multi_filter() {
        let line = LogLine::default();
        let filters = Filters {
            status_min: Some(200),
            status_max: Some(201),
            method: Some(HttpVerb::Get),
            path_prefix: Some("/api".into()),
            min_duration: Some(1.5),
        };
        assert!(!match_line(&line.as_parsed(), &filters));
    }

    #[test]
    fn match_status_min() {
        let line = LogLine::default();
        let filters = Filters {
            status_min: Some(200),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn no_match_status_min() {
        let line = LogLine::default();
        let filters = Filters {
            status_min: Some(201),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn match_status_max() {
        let line = LogLine::default();
        let filters = Filters {
            status_max: Some(201),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn no_match_status_max() {
        let line = LogLine::default();
        let filters = Filters {
            status_max: Some(199),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn match_method() {
        let line = LogLine::default();
        let filters = Filters {
            method: Some(HttpVerb::Get),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn no_match_method() {
        let line = LogLine::default();
        let filters = Filters {
            method: Some(HttpVerb::Post),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn match_path_prefix() {
        let line = LogLine::default();
        let filters = Filters {
            path_prefix: Some("/api".into()),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn match_path_prefix_full() {
        let line = LogLine::default();
        let filters = Filters {
            path_prefix: Some("/api/v1/health".into()),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn no_match_path_prefix() {
        let line = LogLine::default();
        let filters = Filters {
            path_prefix: Some("/assets".into()),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn match_min_duration() {
        let line = LogLine::default();
        let filters = Filters {
            min_duration: Some(1.2),
            ..Default::default()
        };
        assert!(match_line(&line.as_parsed(), &filters))
    }

    #[test]
    fn no_match_min_duration() {
        let line = LogLine::default();
        let filters = Filters {
            min_duration: Some(1.3),
            ..Default::default()
        };
        assert!(!match_line(&line.as_parsed(), &filters))
    }
}
