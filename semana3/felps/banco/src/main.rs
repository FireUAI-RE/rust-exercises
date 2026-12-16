use std::io;

mod models;
mod utils;
use crate::models::account::*;
use crate::models::operations::*;

fn main() {
    let mut accounts: Vec<Account> = Vec::new();

    loop {
        let mut buffer = String::new();
        if let Err(e) = io::stdin().read_line(&mut buffer) {
            println!("Error: {}", e)
        }

        let op: Operation = match match_op(&buffer) {
            Ok(op) => op,
            Err(e) => {
                println!("Error: {}", e);
                continue;
            }
        };

        match exc_op(op, &mut accounts) {
            Ok(msg) => println!("{}", msg),
            Err(e) => println!("Error: {}", e),
        }
    }
}
