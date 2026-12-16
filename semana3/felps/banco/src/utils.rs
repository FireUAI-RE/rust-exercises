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
