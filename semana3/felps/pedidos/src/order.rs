use crate::employee::Chef;

pub enum OrderStatus {
    Pending,
    Preparing { chef: usize },
    Delivered { minutes: f64 }, // qual a diferença de {} pra ()?
    Cancelled(String),
}

pub struct Order {
    id: usize,
    items: Vec<String>,
    status: OrderStatus,
}

impl Order {
    pub fn new(id: usize, products: Vec<String>) -> Self {
        Order {
            id,
            items: products,
            status: OrderStatus::Pending,
        }
    }

    pub fn get_id(&self) -> usize {
        self.id
    }
    pub fn get_items(&self) -> &Vec<String> {
        &self.items
    }
    pub fn get_status(&self) -> &OrderStatus {
        &self.status
    }

    pub fn start(&mut self, chef: &mut Chef) -> Result<(), String> {
        match &self.status {
            OrderStatus::Pending => {
                self.status = OrderStatus::Preparing {
                    chef: chef.get_id(),
                };
                chef.add_order(self);
                Ok(())
            }
            _ => Err("Pedido não pode ser preparado se não estava esperando".to_string()),
        }
    }

    pub fn ready(&mut self, min: f64) -> Result<usize, String> {
        let chef_: usize = match &self.status {
            OrderStatus::Preparing { chef } => *chef,
            _ => return Err("Pedido não pode ser pronto se não estava sendo preparado".to_string()),
        };
        self.status = OrderStatus::Delivered { minutes: min };
        Ok(chef_)
    }

    // retorna o nome do chef SE tiver chef, ou seja, SE status for preparando
    pub fn cancel(&mut self, reason: &str) -> Result<Option<usize>, String> {
        match &self.status {
            OrderStatus::Pending => {
                self.status = OrderStatus::Cancelled(reason.to_string());
                Ok(None)
            }
            OrderStatus::Preparing { chef } => {
                let chef = *chef; // tenho que copiar pq ele é destruido logo em seguida
                self.status = OrderStatus::Cancelled(reason.to_string());
                Ok(Some(chef))
            }
            _ => Err("Pedido não pode ser cancelado se ja foi pronto ou cancelado".to_string()),
        }
    }
}
