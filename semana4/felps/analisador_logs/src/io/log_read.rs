use crate::models::time::check_time;

use crate::models::error::*;
use crate::models::log::{LogEntry, LogLevel};
use crate::models::time::check_date;

pub fn parse_level<'a>(line: &'a str) -> Result<LogLevel, ParseError<'a>> {
    match line.trim() {
        "INFO" => Ok(LogLevel::Info),
        "WARN" => Ok(LogLevel::Warn),
        "ERROR" => Ok(LogLevel::Error),
        "TRACE" => Ok(LogLevel::Trace),
        other => Err(ParseError::InvalidLevel(other)),
    }
}

pub fn parse_line<'a>(line: &'a str) -> Result<LogEntry<'a>, ParseError<'a>> {
    // rsplit + collect faz os elementos ficarem na ORDEM INVERSA!!
    let log_args: Vec<&str> = line.rsplit(';').map(|larg| larg.trim()).collect();
    // trim para tirar as linhas, quem falou pra eu fazer isso foi ia pq eu n tava entendo como usar o map mas agr vi q é trivial rs
    if log_args.len() < 3 {
        return Err(ParseError::MissingArguments);
    }
    // separando a mensagem
    let message = log_args[0];
    if message.is_empty() {
        return Err(ParseError::EmptyMessage);
    }

    // separando o nivel
    let level = parse_level(log_args[1])?;

    // separando o tempo
    let time_line: Vec<&str> = log_args[2].rsplit('T').collect(); // w nome
    if time_line.len() != 2 {
        return Err(ParseError::MissingTime);
    };
    check_time(time_line[0])?;
    check_date(time_line[1])?;
    let time_stamp = time_line[0];
    let date_stamp = time_line[1];

    Ok(LogEntry {
        time_stamp,
        date_stamp,
        level,
        message,
    })
}
