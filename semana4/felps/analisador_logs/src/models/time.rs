use super::error::ParseError;
use std::fmt;

#[derive(Debug)]
pub enum Time{
  Hour,
  Min,
  Sec,
  Year,
  Month,
  Day
}

impl fmt::Display for Time {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      match &self {
          Time::Hour => write!(f, "hour"),
          Time::Min => write!(f, "minute"),
          Time::Sec => write!(f, "second"),
          Time::Year => write!(f, "year"),
          Time::Month => write!(f, "month"),
          Time::Day => write!(f, "day"),
      }
  }
}

pub fn check_date(date: &str ) -> Result<(), ParseError<'_>> {
  let dates: Vec<&str> = date.rsplit("-").collect();
  if dates.len() != 3 {return Err(ParseError::MissingTime);}
  
  let day = dates[0].parse::<u8>()
    .map_err(|_| ParseError::InvalidTime(Time::Day, dates[0]))?;
  let month = dates[1].parse::<u8>()
    .map_err(|_| ParseError::InvalidTime(Time::Month, dates[1]))?;
  let year = dates[2].parse::<u16>()
    .map_err(|_| ParseError::InvalidTime(Time::Year, dates[2]))?;


  if day == 0 {
    return Err(ParseError::IlogicalTime(Time::Day, day))
  }
  // checar cada mes e o numero de dia deles
  let mut exceed = false;
  match month {
    1 | 3 | 5 | 7 | 8 | 10 | 12 => if day > 31 { exceed = true; },
    4 | 6 | 9 | 11 => if day > 30 { exceed = true; },
    2 => { // :(
      let mut limit: u8 = 28;
      // ano bissexto:  todos os anos múltiplos de 4 e que não são múltiplos de 100, com exceção dos múltiplos de 400, deverão ser anos bissextos.
      if year%4 == 0 && year%100 != 0 || year%400 == 0 {
        limit = 29;
      }
      if day > limit { exceed = true; }
    }
    _ => return Err(ParseError::IlogicalTime(Time::Month, month))
  }
  if exceed {
    { return Err(ParseError::NonExistentDay(day, month));}
  }
  Ok(())
}

pub fn check_time(time_line: &str) -> Result<(), ParseError<'_>> {
  let time: Vec<&str> = time_line.rsplit(":").collect();
  if time.len() != 3 { return Err(ParseError::MissingTime) }
  
  let sec = time[0].parse::<u8>()
    .map_err(|_| ParseError::InvalidTime(Time::Sec, time[0]))?;
  let min = time[1].parse::<u8>()
    .map_err(|_| ParseError::InvalidTime(Time::Min, time[0]))?;
  let hour = time[2].parse::<u8>()
    .map_err(|_| ParseError::InvalidTime(Time::Hour, time[0]))?;

  if sec >= 60 {return Err(ParseError::IlogicalTime(Time::Sec, sec));}
  if min >= 60 {return Err(ParseError::IlogicalTime(Time::Min, min));}
  if hour >= 24 {return Err(ParseError::IlogicalTime(Time::Hour, hour));}

  Ok(())
}