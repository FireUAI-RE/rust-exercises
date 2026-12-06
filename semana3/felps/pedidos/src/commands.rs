use std::process::exit;

use crate::employee::{Chef, get_free_chef};
use crate::order_vector::{avg_time, enumerate};

use super::order::Order;
use super::order_vector::{find_mut, print_all, register};

pub enum Command {
    New(Vec<String>),
    Start(usize),
    Ready(usize, f64),
    Cancel(usize, String),
    List,
    Info,
    Employ(String),
    Quit,
}

impl Command {
    pub fn create_order(orders: &mut Vec<Order>, itens: Vec<String>) {
        let prox_id: usize = orders.len(); // isso é seguro?
        let order = Order::new(prox_id, itens);
        register(orders, order);
    }

    pub fn start_order(orders: &mut [Order], chefs: &mut [Chef], id: usize) -> Result<(), String> {
        if let Some(ord) = find_mut(orders, id) {
            let chef = get_free_chef(chefs)?;
            ord.start(chef)?;
        } else {
            return Err("pedido não existe!".to_string());
        }
        Ok(())
    }

    pub fn ready_order(
        orders: &mut [Order],
        chefs: &mut [Chef],
        id: usize,
        time: f64,
    ) -> Result<(), String> {
        if let Some(ord) = find_mut(orders, id) {
            let chef_id: usize = ord.ready(time)?;
            if let Some(chef) = chefs.iter_mut().find(|c| c.get_id() == chef_id) {
                chef.free();
            } else {
                return Err("Erro interno: chefe atribuido não existe".to_string());
            }
        } else {
            return Err("pedido não existe!".to_string());
        }
        Ok(())
    }

    pub fn cancel_order(
        orders: &mut [Order],
        chefs: &mut [Chef],
        id: usize,
        reason: &str,
    ) -> Result<(), String> {
        if let Some(ord) = find_mut(orders, id) {
            if let Some(chef_id) = ord.cancel(reason)? {
                if let Some(chef) = chefs.iter_mut().find(|c| c.get_id() == chef_id) {
                    chef.free();
                } else {
                    return Err("Erro interno: chefe atribuido não existe".to_string());
                }
            } // se n tem chefe, ja cancelou
        } else {
            return Err("pedido não existe!".to_string());
        }
        Ok(())
    }

    pub fn describe() {
        println!("Comandos disponíveis:");
        println!("  NEW <item1> <item2> ...   cria um pedido com os itens informados");
        println!("  START <id>                começa a preparar o pedido com um chef livre");
        println!("  READY <id> <minutos>      marca o pedido como entregue e libera o chef");
        println!("  CANCEL <id> <motivo>      cancela o pedido (libera o chef, se tiver)");
        println!("  LIST                      lista todos os pedidos");
        println!("  INFO                      mostra esta ajuda");
        println!("  EMPLOY <nome>             contrata um chef");
        println!("  QUIT                      encerra o programa");
    }

    pub fn employ_chef(chefs: &mut Vec<Chef>, name: &str) {
        let prox_id = chefs.len();
        let chef = Chef::new(name, prox_id);
        chefs.push(chef);
    }

    pub fn execute_command(
        cmd: Command,
        orders: &mut Vec<Order>,
        chefs: &mut Vec<Chef>,
    ) -> Result<(), String> {
        match cmd {
            Command::New(itens) => Self::create_order(orders, itens),
            Command::Start(id) => Self::start_order(orders, chefs, id)?,
            Command::Ready(id, time) => Self::ready_order(orders, chefs, id, time)?,
            Command::Cancel(id, reason) => Self::cancel_order(orders, chefs, id, &reason)?,
            Command::List => {
                print_all(orders, chefs);
                println!();
                enumerate(orders);
                if let Some(avg) = avg_time(orders) {
                    println!("Tempo médio de entrega: {}", avg);
                } else {
                    println!("Sem pedidos entregues!");
                }
            }
            Command::Info => Self::describe(),
            Command::Employ(name) => Self::employ_chef(chefs, &name),
            Command::Quit => exit(0),
        }
        Ok(())
    }
}
