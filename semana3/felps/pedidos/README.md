# Pedidos

Gerencia os pedidos de um restaurante pelo terminal. Para executar:

```bash
cargo run
```

Digite um comando por linha, com o nome em maiúsculas.

## Comandos

| Comando | O que faz |
| --- | --- |
| `NEW <item1> <item2> ...` | Cria um pedido pendente. Cada palavra é um item. |
| `START <id>` | Começa o preparo com o primeiro chef livre. |
| `READY <id> <minutos>` | Marca o pedido como entregue e informa quanto tempo levou. |
| `CANCEL <id> <motivo>` | Cancela um pedido pendente ou em preparo. |
| `LIST` | Lista todos os pedidos e mostra um resumo com a quantidade em cada estado e o tempo médio de entrega. |
| `INFO` | Mostra os comandos disponíveis. |
| `EMPLOY <nome>` | Contrata um chef. O nome deve ter uma palavra só. |
| `QUIT` | Encerra o programa. |

O `id` é o número entre colchetes no `LIST` e começa em 0.

O programa já começa com dois chefs, Alice e Bob. Cada um prepara um pedido por vez e fica livre quando o pedido é entregue ou cancelado.

## Exemplo

```text
NEW pizza coca
NEW salada
NEW hamburguer
NEW sushi
START 0
READY 0 35
CANCEL 1 sem estoque
START 2
LIST
```

Saída:

```text
[0] pizza, coca: entregue em 35 minutos
[1] salada: cancelado (sem estoque)
[2] hamburguer: em preparo por Alice
[3] sushi: pendente

Pendentes: 1
Em preparo: 1
Entregues: 1
Cancelados: 1
Tempo médio de entrega: 35
```

## Diferenças em relação ao enunciado

- **Chefs:** cada chef é uma `struct` com id, nome e pedido atual. Por isso, `Preparing` guarda o id do chef (`usize`) em vez do nome (`String`).
- **Escolha do chef:** o `START` não recebe o nome do cozinheiro. O programa escolhe o primeiro chef livre e recusa o comando se todos estiverem ocupados.
- **Contratação:** o comando `EMPLOY` adiciona novos chefs.
- **Tempo de entrega:** `minutes` é `f64` em vez de `u32`, então aceita valores como `12.5`.
- **Id do pedido:** é `usize` em vez de `u32`, porque também é a posição do pedido no vetor.
