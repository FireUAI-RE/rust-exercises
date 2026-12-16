#[derive(PartialEq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Trace,
}

pub struct LogEntry<'a> {
    pub time_stamp: &'a str,
    pub date_stamp: &'a str,
    pub level: LogLevel,
    pub message: &'a str,
}
