mod models;
mod io;

use std::env;
use std::fs;

use io::arg_output::{PrintState, decide_state, output};
use io::log_read::parse_line;
use models::log::{LogEntry};
use models::error::ParseError;

fn main() {
    // variaveis gerais
    let mut logs: Vec<LogEntry> = Vec::new();
    let mut errors: Vec<ParseError> = Vec::new();

    // abir o arquivo e pegar o conteúdo
    let args: Vec<String> = env::args().collect();
    if args.len() <= 1 {
        panic!("pass the args: <file_name> <modes>")
    }
    let log_lines: String = fs::read_to_string(&args[1]).expect("file not found!");
    // fazer parse pra cada linha do arquivo

    for log in log_lines.lines(){
        match parse_line(log) {
            Err(err) => errors.push(err),
            Ok(lg) => logs.push(lg)
        }
    }

    let state: PrintState = decide_state(args);
    output(state, logs, errors);
}

// ler o input e dividir, com a ";", em 3:
    // conferir se existe 3
    // hora - struct
    // nivel - enum

    // mensagem - string

// criar um log com esses 3 campos
