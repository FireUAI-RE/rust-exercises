use std::error::Error;
use std::fmt;

use super::time::Time;

#[derive(Debug)]
pub enum ParseError<'a> {
    MissingArguments,
    MissingTime,
    InvalidTime(Time, &'a str), // erros de conversão
    IlogicalTime(Time, u8),     // erros lógicos (dia 32, minuto 78)
    NonExistentDay(u8, u8, u16),
    InvalidLevel(&'a str),
    EmptyMessage,
    LogTimeLine(&'a str, &'a str),
}

impl<'a> fmt::Display for ParseError<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            ParseError::MissingArguments => write!(f, "missing one of the required fields"),
            ParseError::MissingTime => write!(f, "missing fields of the time field"),
            ParseError::InvalidTime(field, date) => write!(f, "'{}' is an invalid {}", date, field),
            ParseError::IlogicalTime(field, date) => {
                write!(f, "'{}' is an invalid {}", date, field)
            }
            // 29 de fevereiro só chega aqui se o ano não for bissexto
            ParseError::NonExistentDay(29, 2, year) => {
                write!(f, "February 29 doesn't exist in {} (not a leap year)", year)
            }
            ParseError::NonExistentDay(day, month, _) => {
                write!(f, "month {} has no day {}", month, day)
            }
            ParseError::InvalidLevel(wrong_level) => {
                write!(f, "'{}' is not a valid log level", wrong_level)
            }
            ParseError::EmptyMessage => write!(f, "the message is empty"),
            ParseError::LogTimeLine(first, last) => write!(
                f,
                "logs are out of order: first entry '{}' is later than the last '{}'",
                first, last
            ),
        }
    }
}

// não entendi pra que serve isso nem se era pra fazer só isso
impl<'a> Error for ParseError<'a> {}

// tipo só pra poder imprimir a liha
pub struct LineError<'a> {
    pub line: usize,
    pub error: ParseError<'a>,
}

impl<'a> fmt::Display for LineError<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LINE {}: {}", self.line, self.error)
    }
}
