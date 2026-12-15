use std::fmt;

use super::time::{Time};
pub enum ParseError<'a> {
  MissingArguments,
  MissingTime,
  InvalidTime(Time, &'a str), // erros de conversão
  IlogicalTime(Time, u8), // erros lógicos (dia 32, minuto 78)
  NonExistentDay(u8, u8),
  InvalidLevel(&'a str),
}

impl<'a> fmt::Display for ParseError<'a> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      match &self {
          ParseError::MissingArguments => write!(f, "missing one of the required fields"),
          ParseError::MissingTime => write!(f, "missing fields of the time field"),
          ParseError::InvalidTime(field, date) => write!(f, "{} is an invalid {}", date, field),
          ParseError::IlogicalTime(field, date) => write!(f, "{} is an invalid {}", date, field),
          ParseError::NonExistentDay(day, month) => write!(f, "{} is not a valid day on month {}", day, month),
          ParseError::InvalidLevel(wrong_level) => write!(f, "{} is not a valid log level", wrong_level)
      }     
  }
}
