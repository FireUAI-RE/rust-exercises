use crate::models::error::ParseError;

use crate::models::log::{LogEntry, LogLevel};

pub struct PrintState {
  all_logs: bool,
  all_errs: bool
}

impl PrintState {
  fn set_logs_true(&mut self){
    self.all_logs = true;
  }

  fn set_errs_true(&mut self){
    self.all_errs = true;
  }
}

pub fn decide_state(args: Vec<String>) -> PrintState {
  let mut state = PrintState{all_errs: false, all_logs: false};
  if args.len() <= 2 { return state; }
  
  for arg in &args[2..] {
    match arg.as_str() {
        "E" => state.set_errs_true(),
        "L" => state.set_logs_true(),
        e => panic!("{} is an invalid argument!", e)
    };
  }
  state
}

pub fn output(state: PrintState, logs: Vec<LogEntry>, errors: Vec<ParseError>) {
  // contadores
  let mut info_ct: u32 = 0;
  let mut error_ct: u32 = 0;
  let mut warn_ct: u32 = 0;
  let mut trace_ct: u32 = 0;

  // impressão de tudo
  if state.all_logs {
    println!("All logs:");
    for log in logs{
        print!("{} ", log.date_stamp.replace("-", "/"));
        print!("[{}] ", log.time_stamp);
        match log.level {
            LogLevel::Info =>{
                print!("INFO ");
                info_ct +=1;
            } 
            LogLevel::Error => {
                print!("ERROR");
                error_ct +=1;
            } 
            LogLevel::Warn => {
                print!("WARN ");
                warn_ct +=1;
            } 
            LogLevel::Trace => {
                print!("TRACE");
                trace_ct +=1;
            } 
        };
        println!(": {}", log.message)
    }
    println!();
  }
  else{
    for log in logs{
        match log.level {
            LogLevel::Info => info_ct +=1,
            LogLevel::Error => error_ct +=1,
            LogLevel::Warn =>  warn_ct +=1,
            LogLevel::Trace => trace_ct +=1,
        };
    }
  }

  println!("Debrief:\n");
  println!("INFO: {}\nERROR: {}\nWARN: {}\nTRACE: {}\n", info_ct, error_ct, warn_ct, trace_ct);

  println!("Invalid lines: {}\n", errors.len());
  if state.all_errs {
    println!("Invalid Logs:");
    for e in errors{
          println!("{}", e);
    }
  }

}