# Analisador de Logs

Lê um arquivo de log, valida cada linha e mostra quantos logs há de cada nível.

## Formato

```
AAAA-MM-DDTHH:MM:SS;NIVEL;mensagem
```

Níveis: `INFO`, `WARN`, `ERROR`, `TRACE`.

## Uso

```bash
cargo run -- <arquivo> [opções]
```

- `L`: imprime todos os logs
- `E`: imprime as linhas inválidas
- `T`: mostra a diferença de tempo entre o primeiro e o último log
- `level=NIVEL`: imprime só os logs de um nível

Exemplo: `cargo run -- logs.txt L E`

exemplos de logs em [test_logs](test_logs/) (gerados pelo claude rs).
