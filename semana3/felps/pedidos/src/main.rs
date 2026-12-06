mod commands;
mod employee;
mod input;
mod order;
mod order_vector;

use commands::Command;
use input::*;
use std::io;

use crate::{employee::Chef, order::Order};

fn main() {
    let mut orders: Vec<Order> = Vec::new();
    let mut chefs: Vec<Chef> = Vec::new();

    // empregando uns chefe só pra n ficar sem
    Command::employ_chef(&mut chefs, "Alice");
    Command::employ_chef(&mut chefs, "Bob");

    loop {
        let mut buffer = String::new();
        if let Err(e) = io::stdin().read_line(&mut buffer) {
            println!("Error: {}", e)
        }

        let cmd: Command = match match_cmd(&buffer) {
            Ok(op) => op,
            Err(e) => {
                println!("Error: {}", e);
                continue;
            }
        };

        match Command::execute_command(cmd, &mut orders, &mut chefs) {
            Ok(_) => (),
            Err(e) => println!("Error: {}", e),
        }
    }
}
