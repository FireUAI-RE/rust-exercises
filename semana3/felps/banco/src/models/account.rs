pub struct Account {
    name: String,
    balance: f64,
    record: Vec<f64>,
}

pub fn find_account_mut<'a>(accounts: &'a mut [Account], name: &str) -> Option<&'a mut Account> {
    let name = name.to_lowercase();
    for ac in accounts {
        if ac.name.to_lowercase() == name {
            return Some(ac);
        }
    }
    None
}

pub fn find_account_unmut<'a>(accounts: &'a [Account], name: &str) -> Option<&'a Account> {
    let name = name.to_lowercase();
    for ac in accounts {
        if ac.name.to_lowercase() == name {
            return Some(ac);
        }
    }
    None
}

impl Account {
    pub fn new(name: &str) -> Account {
        Account {
            name: name.to_string(),
            balance: 0.0,
            record: Vec::new(),
        }
    }

    pub fn deposit(&mut self, value: f64) -> Result<(), String> {
        if value <= 0.0 {
            return Err("Deposite somente valores positivos!".to_string());
        };
        self.balance += value;
        self.record.push(value);
        Ok(())
    }

    pub fn withdraw(&mut self, value: f64) -> Result<(), String> {
        if value <= 0.0 {
            return Err("Retire somente valores positivos!".to_string());
        };
        if value > self.balance {
            return Err("Não é possível sacar mais do que seu saldo!".to_string());
        };
        self.balance -= value;
        self.record.push(value * (-1.0));
        Ok(())
    }

    pub fn check_balance(&self) -> f64 {
        self.balance
    }

    pub fn check_record(&self) -> String {
        let mut stt = format!("Extrato de {}:\n", self.name);
        if self.record.is_empty() {
            stt.push_str("vazio!");
            return stt;
        }

        for &op in &self.record {
            if op >= 0.0 {
                stt.push_str(&format!("+{}\n", op));
            } else {
                stt.push_str(&format!("{}\n", op));
            }
        }

        stt.push_str(&format!("Saldo: {}", self.balance));
        stt
    }
}
