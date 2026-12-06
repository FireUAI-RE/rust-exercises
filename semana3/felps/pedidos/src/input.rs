use crate::commands::Command;

pub fn slice_input(buf: &str) -> Result<Vec<&str>, String> {
    let mut params: Vec<&str> = Vec::new();
    for elem in buf.split_whitespace() {
        params.push(elem);
    }
    if params.is_empty() {
        return Err("Insira 1 comando".to_string());
    }
    Ok(params)
}

pub fn match_cmd(buffer: &str) -> Result<Command, String> {
    let params: Vec<&str> = slice_input(buffer)?;
    match params[0] {
        "NEW" => {
            if params.len() < 2 {
                return Err("Siga o padrão: NEW <itens>".to_string());
            };
            Ok(Command::New(
                params[1..].iter().map(|s| s.to_string()).collect(),
            )) // isso aqui vai pegar só parte dele e copiar para string em vez de &str
        }
        "START" => {
            if params.len() != 2 {
                return Err("Siga o padrão: START <id pedido>".to_string());
            };
            Ok(Command::Start(
                params[1]
                    .parse::<usize>()
                    .map_err(|_| "ID inválido".to_string())?,
            )) // que bo
        }
        "READY" => {
            if params.len() != 3 {
                return Err("Siga o padrão: READY <id pedido> <tempo>".to_string());
            };
            Ok(Command::Ready(
                params[1].parse::<usize>().map_err(|_| "ID inválido")?,
                params[2].parse::<f64>().map_err(|_| "tempo inválido")?,
            ))
        }
        "CANCEL" => {
            if params.len() < 3 {
                return Err("Siga o padrão: CANCEL <id pedido> <motivo>".to_string());
            };
            Ok(Command::Cancel(
                params[1].parse::<usize>().map_err(|_| "ID inválido")?,
                params[2..].join(" "), // juntar os resto do vetor
            ))
        }
        "LIST" => {
            if params.len() != 1 {
                return Err("Siga o padrão: LIST".to_string());
            };
            Ok(Command::List)
        }
        "INFO" => {
            if params.len() != 1 {
                return Err("Siga o padrão: INFO".to_string());
            };
            Ok(Command::Info)
        }
        "EMPLOY" => {
            if params.len() != 2 {
                return Err("Siga o padrão: EMPLOY <nome>".to_string());
            };
            Ok(Command::Employ(params[1].to_string()))
        }
        "QUIT" => {
            if params.len() != 1 {
                return Err("Siga o padrão: QUIT".to_string());
            };
            Ok(Command::Quit)
        }
        _ => Err("Comando inválido!".to_string()),
    }
}
