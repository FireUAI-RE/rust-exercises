use crate::employee::Chef;
use crate::order::{Order, OrderStatus};

// gerenciar vetor de orders
pub fn register(orders: &mut Vec<Order>, order: Order) {
    orders.push(order);
}

// essa função é meio desnecessária
// pub fn find(orders: &mut[Order], id: usize) -> Option<&Order>{
//   if id >= orders.len(){
//     return None;
//   }
//   Some(&orders[id])
// }

pub fn find_mut(orders: &mut [Order], id: usize) -> Option<&mut Order> {
    if id >= orders.len() {
        return None;
    }
    Some(&mut orders[id])
}

pub fn print_all(orders: &[Order], chefs: &[Chef]) {
    if orders.is_empty() {
        println!("SEM PEDIDOS");
    }
    for ord in orders {
        print!("[{}] ", ord.get_id(),);
        // imprimir os itens:
        let num = ord.get_items().len();
        for i in 0..num {
            if i != 0 && i != num {
                print!(", ")
            }
            print!("{}", ord.get_items()[i]);
        }
        print!(": ");
        match ord.get_status() {
            OrderStatus::Pending => println!("pendente"),
            OrderStatus::Preparing { chef } => {
                if let Some(chef) = chefs.iter().find(|c| c.get_id() == *chef) {
                    println!("em preparo por {}", chef.get_name())
                } else {
                    println!("em preparo por chefe inexistente") // isso aqui nunca deveria ser possível de ser alcançado
                }
            }
            OrderStatus::Delivered { minutes } => println!("entregue em {} minutos", minutes),
            OrderStatus::Cancelled(reason) => println!("cancelado ({})", reason),
        }
    }
}

pub fn avg_time(orders: &[Order]) -> Option<f64> {
    let mut time: f64 = 0.0;
    let mut n: f64 = 0.0;

    for ord in orders {
        if let OrderStatus::Delivered { minutes } = ord.get_status() {
            time += minutes;
            n += 1.0;
        }
    }
    if n == 0.0 { None } else { Some(time / n) }
}

pub fn enumerate(orders: &[Order]) {
    let mut pending: u32 = 0;
    let mut preparing: u32 = 0;
    let mut delivered: u32 = 0;
    let mut cancelled: u32 = 0;
    for ord in orders {
        match ord.get_status() {
            OrderStatus::Pending => pending += 1,
            OrderStatus::Preparing { chef: _ } => preparing += 1,
            OrderStatus::Delivered { minutes: _ } => delivered += 1,
            OrderStatus::Cancelled(_) => cancelled += 1,
        }
    }
    println!(
        "Pendentes: {}\nEm preparo: {}\nEntregues: {}\nCancelados: {}",
        pending, preparing, delivered, cancelled
    )
}
