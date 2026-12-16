use super::order::Order;

pub struct Chef {
    id: usize,
    name: String,
    order: Option<usize>,
}

impl Chef {
    pub fn new(name: &str, id: usize) -> Self {
        Chef {
            id,
            name: name.to_string(),
            order: None,
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_id(&self) -> usize {
        self.id
    }

    pub fn add_order(&mut self, order: &Order) {
        self.order = Some(order.get_id());
    }

    pub fn free(&mut self) {
        self.order = None;
    }
}

pub fn get_free_chef(chef: &mut [Chef]) -> Result<&mut Chef, String> {
    // isso aqui me estressou
    if let Some(found_chef) = chef.iter_mut().find(|c| c.order.is_none()) {
        Ok(found_chef)
    } else {
        Err("todos os chefs estão ocupados!".to_string())
    }
}
