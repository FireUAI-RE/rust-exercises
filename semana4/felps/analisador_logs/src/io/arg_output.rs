use crate::models::error::LineError;

use crate::io::log_read::parse_level;
use crate::models::log::{LogEntry, LogLevel};
use crate::models::time::calculate_time_dif;

pub struct PrintState {
    all_logs: bool,
    all_errs: bool,
    time_diference: bool,
    level: Option<LogLevel>,
}

impl PrintState {
    fn set_logs_true(&mut self) {
        self.all_logs = true;
    }

    fn set_errs_true(&mut self) {
        self.all_errs = true;
    }

    fn set_time_true(&mut self) {
        self.time_diference = true;
    }
}

pub fn decide_state(args: Vec<String>) -> PrintState {
    let mut state = PrintState {
        all_errs: false,
        all_logs: false,
        time_diference: false,
        level: None,
    };
    if args.len() <= 2 {
        return state;
    }

    for arg in &args[2..] {
        if let Some(lvl) = arg.strip_prefix("level=") {
            match parse_level(lvl) {
                Ok(l) => state.level = Some(l),
                Err(e) => panic!("{}", e),
            }
            continue;
        }

        match arg.as_str() {
            "E" => state.set_errs_true(),
            "L" => state.set_logs_true(),
            "T" => state.set_time_true(),
            e => panic!("'{}' is an invalid argument!", e),
        };
    }
    state
}

pub fn output(state: PrintState, logs: Vec<LogEntry>, errors: Vec<LineError>) {
    // contadores
    let mut info_ct: u32 = 0;
    let mut error_ct: u32 = 0;
    let mut warn_ct: u32 = 0;
    let mut trace_ct: u32 = 0;

    for log in &logs {
        match log.level {
            LogLevel::Info => info_ct += 1,
            LogLevel::Error => error_ct += 1,
            LogLevel::Warn => warn_ct += 1,
            LogLevel::Trace => trace_ct += 1,
        };
    }

    // impressão de tudo
    if (state.all_logs || !state.level.is_none()) && !logs.is_empty() {
        println!("All logs:");
        for log in &logs {
            if let Some(l) = &state.level
                && log.level != *l
            {
                continue;
            }

            let date: Vec<&str> = log.date_stamp.rsplit("-").collect();
            print!("{}/{}/{} [{}] ", date[0], date[1], date[2], log.time_stamp);
            match log.level {
                LogLevel::Info => print!("INFO "),
                LogLevel::Error => print!("ERROR"),
                LogLevel::Warn => print!("WARN "),
                LogLevel::Trace => print!("TRACE"),
            };
            println!(": {}", log.message);
        }
        println!();
    }

    println!("Debrief:\n");
    println!(
        "INFO: {}\nERROR: {}\nWARN: {}\nTRACE: {}\n",
        info_ct, error_ct, warn_ct, trace_ct
    );

    println!("Invalid lines: {}\n", errors.len());
    if state.all_errs && !errors.is_empty() {
        println!("Invalid Logs:");
        for e in errors {
            println!("{}", e);
        }
        println!();
    }

    // diferença de tempo
    if state.time_diference && !logs.is_empty() {
        let first = &logs[0];
        let last = &logs[logs.len() - 1];
        match calculate_time_dif(first, last) {
            Ok(dif) => println!("time difference of first and last log:\n{}s", dif),
            Err(e) => println!("ERROR while calculating time difference:\n{}", e),
        }
        println!();
    }
}
