use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fmt, io,
    str::FromStr,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum Format {
    Text,
    Json,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum HttpVerb {
    Connect,
    Delete,
    Get,
    Head,
    Options,
    Patch,
    Post,
    Put,
    Trace,
}

impl FromStr for HttpVerb {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "CONNECT" => Ok(Self::Connect),
            "DELETE" => Ok(Self::Delete),
            "GET" => Ok(Self::Get),
            "HEAD" => Ok(Self::Head),
            "OPTIONS" => Ok(Self::Options),
            "PATCH" => Ok(Self::Patch),
            "POST" => Ok(Self::Post),
            "PUT" => Ok(Self::Put),
            "TRACE" => Ok(Self::Trace),
            _ => Err(format!("unknown HTTP verb: '{s}'")),
        }
    }
}

#[derive(Debug)]
pub struct ParsedLine<'a> {
    pub remote_address: &'a str,
    pub timestamp: &'a str,
    pub method: HttpVerb,
    pub path: &'a str,
    pub protocol: &'a str,
    pub status: u16,
    pub bytes_sent: usize,
    pub response_time_ms: f32,
    pub user_agent: &'a str,
}

#[derive(Debug)]
pub struct RawParsedLine<'a> {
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

#[derive(Debug)]
pub enum ParseError {
    Io(io::Error),
    Strict { line: usize, message: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Io(err) => write!(f, "I/O error: {err}"),
            ParseError::Strict { line, message } => {
                write!(f, "malformed input in line {line}: {message}")
            }
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseError::Io(err) => Some(err),
            ParseError::Strict { .. } => None,
        }
    }
}

impl From<io::Error> for ParseError {
    fn from(err: io::Error) -> Self {
        ParseError::Io(err)
    }
}

#[derive(Default, Debug)]
pub struct Stats {
    pub lines: usize,
    pub matched: usize,
    pub error: usize,
    pub bytes_volume: usize,
    pub response_times: Vec<f32>,
    pub status_codes: HashMap<u16, usize>,
    pub route_distribution: HashMap<String, usize>,
}

impl Stats {
    pub fn new() -> Self {
        Default::default()
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Output {
    pub summary: Summary,
    pub traffic: Traffic,
    pub latency_ms: Latency,
    pub status_codes: BTreeMap<String, usize>,
    pub top_routes: Vec<RouteCount>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub total_lines: usize,
    pub matched_lines: usize,
    pub error_lines: usize,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Traffic {
    pub total_bytes: usize,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Latency {
    pub min: f32,
    pub mean: f32,
    pub p95: f32,
    pub max: f32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct RouteCount {
    pub path: String,
    pub count: usize,
}
