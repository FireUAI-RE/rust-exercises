use std::process::exit;

use super::account::Account;
use crate::models::account::find_account_unmut;
use crate::models::{account::find_account_mut, operations::Operation::Quit};
use crate::utils::slice_input;

pub enum Operation {
    Open(String),
    Deposit(String, f64),
    Withdraw(String, f64),
    Balance(String),
    Statement(String),
    Quit,
}

pub fn match_op(op: &str) -> Result<Operation, String> {
    let params: Vec<&str> = slice_input(op)?;
    match params[0] {
        "OPEN" => {
            if params.len() != 2 {
                return Err("Siga o padrão: OPEN <nome>".to_string());
            };
            Ok(Operation::Open(params[1].to_string()))
        }
        "DEPOSIT" => {
            if params.len() != 3 {
                return Err("Siga o padrão: DEPOSIT <nome> <valor>".to_string());
            };
            Ok(Operation::Deposit(
                params[1].to_string(),
                params[2]
                    .parse::<f64>()
                    .map_err(|_| "Valor inválido".to_string())?,
                // map_err mapeia um tipo de erro do result para outro (quem diria)
                // o início é uma closure, usada para receber o argumento de retorno
                // mas eu n vou usar ele ent fds
            ))
        }
        "WITHDRAW" => {
            if params.len() != 3 {
                return Err("Siga o padrão: WITHDRAW <nome> <valor>".to_string());
            };
            Ok(Operation::Withdraw(
                params[1].to_string(),
                params[2]
                    .parse::<f64>()
                    .map_err(|_| "Valor inválido".to_string())?,
            ))
        }
        "BALANCE" => {
            if params.len() != 2 {
                return Err("Siga o padrão: BALANCE <nome>".to_string());
            };
            Ok(Operation::Balance(params[1].to_string()))
        }
        "STATEMENT" => {
            if params.len() != 2 {
                return Err("Siga o padrão: STATEMENT <nome>".to_string());
            };
            Ok(Operation::Statement(params[1].to_string()))
        }
        "QUIT" => Ok(Quit),
        _ => Err("Comando inválido!".to_string()),
    }
}

pub fn exc_op(op: Operation, accts: &mut Vec<Account>) -> Result<String, String> {
    // o parametro PRECISA ser Vec, não pode ser [], pq vou ter que mudar o tamanho dele
    match op {
        Operation::Open(name) => {
            accts.push(Account::new(&name));
            Ok(format!("Conta de {} aberta", name))
        }
        Operation::Deposit(name, value) => {
            if let Some(account) = find_account_mut(accts, &name) {
                account.deposit(value)?;
                return Ok(format!("Depósito de {:.2} na conta de {}", value, name));
            }
            Err(format!("Conta {} não encontrada!", name))
        }
        Operation::Withdraw(name, value) => {
            if let Some(account) = find_account_mut(accts, &name) {
                account.withdraw(value)?;
                return Ok(format!("Saque de {:.2} na conta de {}", value, name));
            }
            Err(format!("Conta {} não encontrada!", name))
        }
        Operation::Balance(name) => {
            if let Some(account) = find_account_unmut(accts, &name) {
                return Ok(format!("Saldo de {}: {:.2}", name, account.check_balance()));
            }
            Err(format!("Conta {} não encontrada!", name))
        }
        Operation::Statement(name) => {
            if let Some(account) = find_account_unmut(accts, &name) {
                return Ok(account.check_record());
            }
            Err(format!("Conta {} não encontrada!", name))
        }
        Operation::Quit => exit(1),
    }
}
