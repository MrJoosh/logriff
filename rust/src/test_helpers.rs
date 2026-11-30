use crate::{
    parser::validate_line,
    types::{ParsedLine, RawParsedLine},
};

#[derive(Debug, Clone)]
pub struct LogLine<'a> {
    pub remote_address: &'a str,
    pub timestamp: &'a str,
    pub method: &'a str,
    pub path: &'a str,
    pub protocol: &'a str,
    pub status: &'a str,
    pub bytes_sent: &'a str,
    pub response_time_ms: &'a str,
    pub user_agent: &'a str,
}

impl<'a> Default for LogLine<'a> {
    fn default() -> Self {
        Self {
            remote_address: "192.168.1.10",
            timestamp: "06/Nov/2026:08:12:01 +0000",
            method: "GET",
            path: "/api/v1/health",
            protocol: "HTTP/1.1",
            status: "200",
            bytes_sent: "42",
            response_time_ms: "1.2",
            user_agent: "Go-http-client/1.1",
        }
    }
}

impl<'a> LogLine<'a> {
    pub fn as_string(&self) -> String {
        format!(
            r#"{} - - [{}] "{} {} {}" {} {} {} "{}""#,
            self.remote_address,
            self.timestamp,
            self.method,
            self.path,
            self.protocol,
            self.status,
            self.bytes_sent,
            self.response_time_ms,
            self.user_agent
        )
    }
    pub fn as_raw_parsed(&self) -> RawParsedLine<'a> {
        RawParsedLine {
            remote_address: self.remote_address,
            timestamp: self.timestamp,
            method: self.method,
            path: self.path,
            protocol: self.protocol,
            status: self.status,
            bytes_sent: self.bytes_sent,
            response_time_ms: self.response_time_ms,
            user_agent: self.user_agent,
        }
    }
    pub fn as_parsed(&self) -> ParsedLine<'a> {
        validate_line(&self.as_raw_parsed()).expect("test fixtures should be valid")
    }
}
