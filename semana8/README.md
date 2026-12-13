# Concorrência e Programação Assíncrona

Na semana passada, vimos como organizar projetos em crates e módulos e como escrever nossas próprias macros. Agora, na última semana dessa pequena introdução à linguagem vamos explorar um dos assuntos onde ela mais brilha: *concorrência e paralelismo*. Lembrem-se que uma das promessas da linguagem é justamente *fearless concurrency*, ou seja, você não precisa se preocupar com data races.

O objetivo desta semana é entender como executar diferentes partes de um programa de maneira concorrente, aprender a criar e coordenar threads, compartilhar dados com segurança e conhecer os mecanismos que Rust oferece para impedir *race conditions*. Também vamos estudar programação assíncrona, entender o funcionamento de `Future`, `async` e `await` e descobrir como isso se relaciona com concorrência e paralelismo.

Apesar de sempre aparecerem juntos, esses conceitos não são a mesma coisa. Threads permitem executar diferentes partes do programa em paralelo, enquanto programação assíncrona permite coordenar várias tarefas sem necessariamente precisar de uma thread para cada uma delas.

Rust possui ferramentas para os dois modelos, e o mais interessante é que o sistema de ownership e `trait`s que estudamos nas semanas anteriores continua sendo fundamental para garantir a segurança dessas operações.

## Instruções Gerais

Como sempre:

- Crie projetos novos com `cargo new`.
- Organize o programa em funções e módulos sempre que fizer sentido.
- Não utilize crates externas, **com exceção de Tokio**, que será utilizado para executar código assíncrono.
- O programa deve compilar sem warnings do `cargo clippy` (os amarelos).
- Execute `cargo fmt` antes da entrega.
- Entradas inválidas fornecidas pelo usuário não devem causar `panic`.
- Não utilize `unwrap()` ou `expect()` para processar dados fornecidos pelo usuário.
- Não utilize `clone()` apenas para contornar problemas de borrowing.
- Não é necessário utilizar macros ou outras features mais avançadas, fica a seu critério.
- A organização do programa faz parte do exercício.
- Cada atividade indica os principais conceitos para que você possa revisar quando quiser.

# Concorrência

Vamos começar lidando diretamente com a confusão mais comum 

## Concorrência vs Paralelismo

Essas duas palavras são frequentemente utilizadas como sinônimos, mas representam ideias diferentes.

**Concorrência** é a capacidade de trabalhar em múltiplas tarefas durante um mesmo período. Não significa necessariamente "ao mesmo tempo": o processador pode alternar entre elas, dando a impressão de que estão acontecendo simultaneamente porque a troca é muito rápida.

**Paralelismo** acontece quando múltiplas operações são efetivamente executadas ao mesmo tempo, geralmente utilizando diferentes núcleos do processador.

Um processador com apenas um núcleo consegue executar operações concorrentemente, alternando entre elas, mas não consegue executar duas instruções simultaneamente naquele núcleo.

Essa distinção será importante quando chegarmos em programação assíncrona.

## Threads

Uma thread é uma sequência independente de execução dentro de um processo.

Até agora, todos os nossos programas possuíam essencialmente uma única thread: a que começa na função `main`.

Rust permite criar outras threads utilizando a biblioteca padrão:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("{i} da nova thread");
        }
    });

    for i in 1..5 {
        println!("{i} da main");
    }

    handle.join();
}
```

Tentem executar, o resultado deve ser ligeiramente diferente entre execuções.

O `thread::spawn` cria uma nova thread e recebe uma closure que representa o código que será executado nela.

Enquanto essa thread trabalha, a thread principal continua executando suas próprias operações.

Repare no retorno de `spawn`: recebemos um `JoinHandle`.

Ele permite aguardar o término da thread utilizando `.join()`.

Isso é importante porque, se a função `main` terminar, o processo pode encerrar mesmo que as outras threads ainda estejam executando.

Além disso, `.join()` devolve um `Result`, pois a thread pode entrar em `panic`. Em código real, precisamos tratar essa possibilidade:

```rust
match handle.join() {
    Ok(()) => println!("Thread finalizada"),
    Err(_) => println!("A thread entrou em panic"),
}
```

Uma thread pode devolver um valor, e esse valor será disponibilizado pelo `join()`:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        10 + 20
    });

    match handle.join() {
        Ok(result) => println!("Resultado: {result}"),
        Err(_) => println!("Falha na thread"),
    }
}
```

### `move` e ownership

Lembram das closures que vimos na semana 5? Agora precisamos entender uma interação bastante importante entre elas e as threads.

Imagine que queremos utilizar um vetor criado na thread principal:

```rust
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];

    let handle = thread::spawn(|| {
        println!("{:?}", numbers);
    });

    handle.join();
}
```

O código não compila.

O problema é que a thread criada pode continuar executando mesmo depois que o escopo da função que a criou terminou, ou seja, o compilador não pode garantir que a referência para `numbers` continuará válida durante toda a execução.

Sim, o borrow checker funciona mesmo entre threads diferentes.

Podemos resolver isso utilizando `move`:

```rust
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("{:?}", numbers);
    });

    handle.join();
}
```

Agora a closure assume ownership do vetor, o que significa que daquele momento em diante não podemos utilizar ele na thread principal. A thread passa a ser responsável por ele, e não precisamos nos preocupar com uma referência pendurada.

Uma observação: `thread::spawn` exige que a closure e seu retorno sejam compatíveis com `'static` e `Send`. Isso acontece porque o compilador não consegue determinar antecipadamente quanto tempo a thread ficará executando.

Isso ocorre porque a thread não pode depender de referências emprestadas que possam deixar de existir enquanto ela ainda está executando, esses `trait`s garantem que é esse o caso.

## Message Passing

Agora surge um problema interessante.

Até aqui, criamos threads independentes, mas e se elas precisarem trocar informações? Esse é o momento em que esse assunto começa a complicar.

Uma abordagem bastante utilizada em programação concorrente é chamada de *message passing*.

A ideia é simples: em vez de compartilhar diretamente a memória, diferentes partes do programa comunicam-se enviando mensagens, isso evita race conditions em geral. Sobre isso, Go popularizou a seguinte frase:

"Não comunique compartilhando memória; compartilhe memória comunicando."

Rust oferece uma abstração chamada `channel` para isso.

### Channels

Um channel possui duas extremidades:

- `Sender`: responsável por enviar mensagens.
- `Receiver`: responsável por recebê-las.

Podemos criar um utilizando `std::sync::mpsc`:

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();

    tx.send(String::from("Olá da outra thread!"));

    let message = rx.recv();

    println!("{:?}", message);
}
```

O nome `mpsc` significa *multiple producer, single consumer*.

Isso significa que podemos ter vários produtores enviando mensagens para um único consumidor.

O `send` devolve um `Result`, porque pode acontecer de o receptor já ter sido destruído. O `recv` também devolve um `Result`, porque o canal pode ser fechado antes de recebermos uma mensagem.

Vamos ver uma aplicação com threads:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let message = String::from("Olá da outra thread!");

        tx.send(message);
    });

    match rx.recv() {
        Ok(message) => println!("{message}"),
        Err(_) => println!("O canal foi fechado"),
    }
}
```

Repare que `tx` foi movido para dentro da thread. Ela passa a ser responsável por enviar mensagens.

Também existe uma operação bastante conveniente: podemos iterar diretamente sobre o `Receiver`:

```rust
for message in rx {
    println!("{message}");
}
```

O loop continua enquanto existirem mensagens disponíveis e termina quando todos os transmissores forem destruídos.

### Vários produtores

O interessante é que podemos clonar o `Sender` para criar diferentes produtores:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone();

    thread::spawn(move || {
        tx1.send(String::from("Mensagem 1"));
    });

    thread::spawn(move || {
        tx.send(String::from("Mensagem 2"));
    });

    for message in rx {
        println!("{message}");
    }
}
```

Agora duas threads diferentes enviam mensagens para o mesmo receptor.

Obviamente, não existe garantia da ordem em que essas mensagens serão recebida: Isso depende de quando cada thread executar sua operação de envio.

Essa é uma das características mais importantes de concorrência: a ordem de execução costuma ser não determinística.

## Shared State Concurrency

Message passing é uma abordagem bastante interessante, mas não é a única.

Outra possibilidade é permitir que várias threads acessem o mesmo dado.

Isso é chamado de *shared state concurrency*.

Lembram de `Rc` e `RefCell` da semana passada? Agora precisamos de estruturas semelhantes, mas que possam trabalhar de maneira segura entre threads.

### `Mutex<T>`

Um `Mutex` é uma estrutura que garante acesso exclusivo a determinado dado, ele funciona como um juiz que só permite um acesso ao recurso por vez, chamamos essa operação de obter um `lock` sobre o recurso.

No caso, precisamos explicitamente adquirit o lock e, quando a thread termina de utilizá-lo, o lock é liberado automaticamente.

```rust
use std::sync::Mutex;

fn main() {
    let counter = Mutex::new(0);

    {
        let mut value = counter.lock().unwrap();

        *value += 1;
    }

    println!("{:?}", counter);
}
```

O método `lock()` devolve um `Result` contendo um `MutexGuard`, que funciona como uma referência mutável protegida pelo mutex.

Quando esse guard deixa de existir, o lock é liberado.

Repare que utilizamos um bloco para limitar o tempo durante o qual a referência mutável permanece ativa, assim, se outra thread tentar acessar o mesmo mutex enquanto ele estiver bloqueado, precisará esperar até que o lock seja liberado.

É justamente assim que evitamos que duas threads modifiquem o mesmo valor simultaneamente.

Um detalhe: o `unwrap()` do exemplo é apenas para simplificar. Em uma implementação real, devemos considerar também o caso em que o mutex está *poisoned* que acontece quando uma thread entra em `panic` enquanto mantém o lock. O Rust sinaliza essa situação porque o estado compartilhado pode ter sido deixado inconsistente("envenenado").

### `Arc<T>`

O `Mutex` garante exclusão mútua, mas ainda precisamos compartilhar ownership do mesmo mutex entre diferentes threads, o que pode ser um problema.

Na semana passada vimos `Rc`, que permite múltiplos owners utilizando contagem de referências. O problema é que a implementação dele é mais simples e portanto não é thread-safe.

Para isso, existe `Arc<T>`, abreviação de *Atomically Reference Counted*, que funciona da mesma maneira mas para threads.

Podemos combinar os dois:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let mut handles = Vec::new();

    for _ in 0..10 {
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            if let Ok(mut value) = counter.lock() {
                *value += 1;
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        if handle.join().is_err() {
            println!("Uma thread falhou");
        }
    }

    match counter.lock() {
        Ok(value) => println!("Resultado: {value}"),
        Err(_) => println!("O mutex foi envenenado"),
    }
}
```

Agora temos dez threads incrementando o mesmo contador.

A combinação funciona da seguinte maneira:

- `Arc` permite que diferentes threads compartilhem ownership do mesmo objeto.
- `Mutex` garante que somente uma thread por vez modifique o contador.

Essa combinação é muito utilizada junto, se acostume com ela.

É importante entender que `Arc` sozinho não torna qualquer dado thread-safe. Ele apenas torna segura a contagem de referências. O tipo interno ainda precisa satisfazer as regras de segurança de concorrência que o Rust garante por meio de `trait`s especiais.

### `Send` e `Sync`

Lembram dos traits que estudamos anteriormente? Rust possui dois traits especiais que aparecem bastante em programação concorrente:

`Send` indica que um tipo pode ter sua propriedade transferida entre threads de maneira segura.

`Sync` indica que referências imutáveis para um tipo podem ser compartilhadas entre threads de maneira segura.

Uma maneira de memorizar:

A maioria dos tipos comuns implementa esses traits automaticamente, desde que seus componentes também sejam compatíveis.

Por exemplo:

- `String` implementa `Send` e `Sync`, assim como os tipos primitivos da linguagem.
- `Arc<T>` pode ser compartilhado entre threads quando `T` satisfaz os requisitos necessários.

Um exemplo negativo é:
- `Rc<T>` não implementa `Send` nem `Sync`.


Esses traits são fundamentais para o funcionamento de `thread::spawn`, `Arc` e várias outras abstrações de concorrência, porém, normalmente não precisamos implementar `Send` e `Sync` manualmente. O compilador consegue verificar essas propriedades a partir dos tipos utilizados e garantir na maioria dos casos que a operação é segura.

## Threads: quando utilizar cada abordagem?

Considerando esses dois modelos apresentados, quando usamos cada um deles?

**Message passing:**

Uma thread envia uma mensagem para outra através de um canal. É interessante quando queremos dividir o trabalho em tarefas independentes e comunicar resultados sem compartilhar diretamente a memória.

**Shared state:**

Várias threads compartilham o mesmo dado, utilizando mecanismos de sincronização como `Mutex`. É interessante quando realmente precisamos acessar e modificar um estado comum e ficar repassando resultados seria inconveniente em comparação.

Também é importante lembrar que Rust impede data races através do sistema de tipos, mas isso não significa que todo problema de concorrência desaparece, existem MUITOS deles: Deadlocks, starvation e condições de corrida lógicas ainda podem acontecer.

Por exemplo, duas threads podem adquirir locks em ordens diferentes e ficar esperando indefinidamente uma pela outra. O compilador é ótimo mas não consegue impedir todos esses problemas para você.

# Programação Assíncrona

Até aqui, utilizamos threads para executar diferentes tarefas. Entretanto, criar uma thread para cada operação pode ser bastante caro quando temos milhares de tarefas que passam a maior parte do tempo esperando alguma coisa, pois o processo de criação de uma thread é bem custoso ao SO.

Imagine por exemplo um servidor que recebe milhares de requisições HTTP: a maior parte do tempo ele não está sendo utilizada para executar cálculos: o programa está esperando respostas de outros servidores, acesso ao banco de dados ou operações de rede.

Criar uma thread para cada requisição pode desperdiçar bastante memória e recursos do sistema operacional.

É aqui que entra a programação assíncrona.

## I/O-bound vs CPU-bound

Existem principalmente dois tipos de trabalho para esse caso:

**CPU-bound:** operações limitadas pela capacidade de processamento do processador. Exemplos: criptografia, compressão, processamento de imagens e cálculos matemáticos.

**I/O-bound:** operações limitadas pela entrada e saída de dados. Exemplos: requisições HTTP, consultas a bancos de dados, leitura de arquivos e comunicação com outros serviços.

Essa distinção é importante porque diferentes modelos de concorrência são adequados para diferentes situações.

Threads são especialmente úteis quando queremos executar trabalhos que precisam realmente de capacidade de processamento em paralelo.

Async é mais interessante quando temos muitas operações que passam boa parte do tempo aguardando algum evento externo.

Além disso, podemos sempre usar um pouco de cada abordagem.

## O que significa ser assíncrono?

Até agora, nossas funções eram essencialmente síncronas: quando chamávamos uma função, ela executava seu trabalho e devolvia o resultado antes de continuarmos.

Imagine:

```rust
fn download_file() {
    // espera alguns segundos
}

fn main() {
    download_file();

    println!("Download finalizado");
}
```

Enquanto `download_file` estiver executando, a função `main` não consegue continuar: isso é um comportamento bloqueante.

Agora imagine que queremos realizar outras operações enquanto esperamos o download terminar, o que é um uso mais eficiente do nosso tempo.

A ideia da programação assíncrona é permitir que uma operação suspenda sua execução quando não pode avançar e devolva o controle para um executor, permitindo que outras operações façam progresso sem precisar criar uma thread para cada execução.

## `Future`

A abstração central da programação assíncrona em Rust é o trait `Future`.

Um `Future` representa uma computação que produzirá algum valor no futuro.

Sua assinatura simplificada é:

```rust
trait Future {
    type Output;

    fn poll(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Self::Output>;
}
```

Não precisamos entender todos esses tipos agora. O detalhe importante é o retorno:

```rust
enum Poll<T> {
    Ready(T),
    Pending,
}
```

- `Ready`: a operação terminou e temos o resultado.
- `Pending`: a operação ainda não terminou e precisamos aguardar.

O executor é responsável por continuar verificando o progresso dessas operações quando elas podem avançar toda vez que uma interrupção do SO acontecer.

Uma observação bastante importante: criar um `Future` não significa que sua execução começou automaticamente. Ele precisa ser executado por um executor, que ficará responsável por chamar `poll` e coordenar seu progresso.

É justamente aqui que entra `async`.

## `async` e `await`

Rust oferece uma sintaxe bastante conveniente para trabalhar com futures.

Podemos declarar uma função assíncrona:

```rust
async fn say_hello() {
    println!("Olá!");
}
```

Essa função não retorna `()`, como uma função convencional faria. Ela retorna um tipo que implementa `Future` e cuja saída é `()`.

Ou seja, chamar uma função `async` cria uma computação que ainda precisa ser executada.

Para aguardar seu resultado, utilizamos `await`:

```rust
async fn main_task() {
    say_hello().await;
}
```

O `.await` aguarda o término da operação e, enquanto ela estiver pendente, permite que o executor execute outras tarefas.

Pense no `await` como um ponto em que você marcou explicitamente que a execução pode ser suspensa temporariamente.

### Executando código assíncrono

Existe um pequeno problema: a biblioteca padrão do Rust não fornece um runtime assíncrono geral.

Diferentemente de outras linguagens, Rust deixa a escolha do executor e do runtime para bibliotecas externas.

Entretanto, um dos mais utilizados é o Tokio, a crate não-oficial oficial para lidar com Futures.

Para utilizá-lo, adicionamos ao nosso `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

Agora podemos escrever:

```rust
#[tokio::main]
async fn main() {
    say_hello().await;
}
```

O atributo `#[tokio::main]` é uma macro que prepara o runtime e executa nossa função assíncrona.

Não confundam `async` com o runtime: a linguagem fornece a sintaxe e a abstração `Future`, enquanto o Tokio fornece a infraestrutura que executa essas operações.

### Simulando operações assíncronas

Vamos imaginar que temos uma função que demora algum tempo para responder:

```rust
use std::time::Duration;

async fn download(name: &str) {
    println!("Iniciando {name}");

    tokio::time::sleep(Duration::from_secs(2)).await;

    println!("Finalizado {name}");
}
```

O `tokio::time::sleep` é uma operação assíncrona.

Diferentemente de `std::thread::sleep`, ele não bloqueia a thread enquanto espera. O executor pode utilizar esse tempo para executar outras tarefas.

Compare:

```rust
std::thread::sleep(Duration::from_secs(2));
```

com:

```rust
tokio::time::sleep(Duration::from_secs(2)).await;
```

A primeira bloqueia a thread atual. A segunda suspende a tarefa assíncrona, permitindo que outras operações sejam executadas pelo runtime. Rode o exemplo usando os dois métodos e veja a diferença de tempo de execução do programa.

## Executando múltiplas Futures

Até agora, vimos como aguardar uma operação assíncrona. Mas e quando temos várias?

Uma primeira tentativa seria:

```rust
#[tokio::main]
async fn main() {
    download("Arquivo A").await;
    download("Arquivo B").await;
    download("Arquivo C").await;
}
```

O problema é que estamos aguardando cada operação antes de iniciar a próxima. Na prática, elas são executadas sequencialmente.

Podemos utilizar a macro `tokio::join!` para aguardar múltiplas futures concorrentemente:

```rust
#[tokio::main]
async fn main() {
    let first = download("Arquivo A");
    let second = download("Arquivo B");
    let third = download("Arquivo C");

    tokio::join!(first, second, third);
}
```

Agora o executor pode alternar entre as três operações enquanto elas aguardam, é quase um malabarismo.

Se todas demorarem dois segundos, o tempo total ficará próximo de dois segundos, em vez de seis.

É importante entender que `join!` não cria novas threads. Ele coordena múltiplas futures dentro da mesma tarefa, permitindo que façam progresso concorrentemente.

## Tasks e `tokio::spawn`

Existe também uma maneira de criar tarefas independentes no runtime usando `tokio::spawn`:

```rust
#[tokio::main]
async fn main() {
    let first = tokio::spawn(async {
        download("Arquivo A").await;
    });

    let second = tokio::spawn(async {
        download("Arquivo B").await;
    });

    if first.await.is_err() {
        println!("A primeira tarefa falhou");
    }

    if second.await.is_err() {
        println!("A segunda tarefa falhou");
    }
}
```

Diferentemente de `join!`, agora estamos criando tasks separadas, que serão gerenciadas pelo scheduler do Tokio.

Uma task pode executar na mesma thread que criou outras tasks ou em outra thread do runtime, dependendo de sua configuração.

O `JoinHandle` devolvido por `tokio::spawn` funciona de maneira semelhante ao que vimos com threads: podemos utilizá-lo para aguardar a conclusão da tarefa e obter seu resultado.

Existe também uma exigência importante: tarefas criadas com `tokio::spawn` precisam ser `Send + 'static`.

Isso significa que não podemos simplesmente emprestar referências locais para uma task que pode continuar executando depois que o escopo original terminar, da mesma forma que vimos com threads anteriormente. Nesse caso, resolvemos da mesma forma, com `move`.


### `join!` vs `spawn`

É importante entender a diferença:

- `join!`: executa múltiplas futures concorrentemente, dentro da mesma task.
- `spawn`: cria tasks independentes que são agendadas pelo runtime.

O primeiro é ótimo quando temos um conjunto conhecido de operações que queremos aguardar em conjunto.

O segundo é especialmente útil quando queremos iniciar tarefas independentes e deixar o runtime gerenciá-las.

## Threads vs Async

Async não substitui threads, e threads não substituem async. Em sistemas reais, é bastante comum utilizar os dois em conjunto.

Por exemplo, um servidor pode receber milhares de conexões utilizando async, mas executar uma operação pesada de processamento de imagens em um conjunto separado de threads.

O próprio Tokio disponibiliza `spawn_blocking` para esse tipo de situação: executar operações bloqueantes em uma thread dedicada, sem interromper o trabalho normal do executor.

Esse tipo de combinação é bastante comum em aplicações de alto desempenho.

# Juntando tudo

Vamos pensar em um exemplo que combina esses conceitos.

Imagine um servidor que recebe diferentes requisições:

1. A requisição chega.
2. Uma task assíncrona começa a processá-la.
3. Enquanto aguarda uma resposta de outro serviço, o runtime executa outras tasks.
4. Quando a resposta chega, a task original continua.
5. Caso seja necessário realizar algum cálculo pesado, podemos delegar esse trabalho para uma thread.

Enquanto isso, precisamos compartilhar alguns dados entre as diferentes partes do programa. Podemos utilizar `Arc<Mutex<T>>`, enviar mensagens por channels ou combinar as duas abordagens.

Essa arquitetura aparece em servidores web, bancos de dados, sistemas distribuídos e praticamente qualquer aplicação que precise coordenar muitas operações simultaneamente.

Essa também é uma das grandes forças do Rust: combinar controle de baixo nível, segurança de memória e abstrações de alto nível sem abandonar o sistema de tipos.

## Exercícios de Fixação

Esses são para treinar sua mente e te colocar para pensar, não precisa entregar. Façam os que sentirem que vão te ajudar.

### 1. Concorrência ou paralelismo?

Classifique cada situação e explique:

a) Um processador com um único núcleo alterna entre duas tarefas.

b) Dois núcleos executam cálculos diferentes simultaneamente.

c) Um servidor possui milhares de operações assíncronas aguardando respostas de rede.

d) Duas threads executam cálculos pesados em núcleos diferentes.

### 2. Entenda `join`

Considere:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        10 + 20
    });

    println!("Resultado: {:?}", handle.join());
}
```

a) Qual é o tipo de retorno de `thread::spawn`?

b) O que `join()` faz?

c) Por que seu retorno é um `Result`?

d) Modifique o código para imprimir diretamente o resultado da operação, tratando uma possível falha da thread.

### 3. Ownership entre threads

O código abaixo não compila:

```rust
use std::thread;

fn main() {
    let message = String::from("Olá");

    let handle = thread::spawn(|| {
        println!("{message}");
    });

    handle.join();
}
```

a) Qual é o problema?

b) Como `move` resolve essa situação?

c) Depois de utilizar `move`, ainda podemos utilizar `message` na thread principal?

### 4. Message Passing

Implemente um programa com duas threads produtoras e uma thread consumidora.

Cada produtora deve enviar cinco mensagens através de um channel.

A consumidora deve imprimir todas as mensagens recebidas até que os transmissores sejam destruídos.

Utilize `clone()` no `Sender` para criar as duas produtoras.

### 5. Shared State

Considere:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let mut handles = Vec::new();

    for _ in 0..10 {
        let counter = Arc::clone(&counter);

        handles.push(thread::spawn(move || {
            if let Ok(mut value) = counter.lock() {
                *value += 1;
            }
        }));
    }

    for handle in handles {
        let _ = handle.join();
    }
}
```

a) Por que precisamos de `Arc`?

b) Por que precisamos de `Mutex`?

c) O que aconteceria se substituíssemos `Arc` por `Rc`?

d) Qual seria o problema se removêssemos o `Mutex`?

e) Qual valor esperamos encontrar no contador depois que todas as threads terminarem?

### 6. `Send` e `Sync`

Explique as diferenças entre os dois traits.

Depois, diga quais dos seguintes tipos podem ser compartilhados entre threads e por quê:

- `String`
- `Rc<String>`
- `Arc<String>`
- `Mutex<String>`
- `Arc<Mutex<String>>`

### 7. Futures são lazy?

Considere:

```rust
async fn calculate() -> i32 {
    println!("Calculando...");
    42
}

#[tokio::main]
async fn main() {
    let future = calculate();

    println!("Future criada");
}
```

a) A mensagem `"Calculando..."` será impressa?

b) Por que chamar uma função `async` não executa imediatamente seu corpo?

c) O que precisamos fazer para obter o resultado?

d) Qual é a responsabilidade do runtime?

### 8. Sequencial ou concorrente?

Considere:

```rust
#[tokio::main]
async fn main() {
    download("A").await;
    download("B").await;
}
```

a) As operações são concorrentes?

b) Como podemos modificar o código para executá-las concorrentemente?

c) Qual a diferença entre utilizar `tokio::join!` e `tokio::spawn`?

### 9. Compila? Explique.

a)

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let value = Rc::new(42);

    thread::spawn(move || {
        println!("{value}");
    });
}
```

b)

```rust
#[tokio::main]
async fn main() {
    let value = String::from("Rust");

    tokio::spawn(async {
        println!("{value}");
    });
}
```

c)

```rust
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        42
    });

    let result = handle.await;

    println!("{result:?}");
}
```

Se não compilar, explique o motivo e corrija o código mudando o mínimo possível.

## Aprofundamento

Caso queiram se aprofundar mais, leiam os capítulos 16 e 17 do livro *The Rust Programming Language*:

- Capítulo 16, concorrência: https://doc.rust-lang.org/book/ch16-00-concurrency.html
- Capítulo 17, programação assíncrona: https://doc.rust-lang.org/book/ch17-00-async-await.html

O capítulo 16 é importante para entender melhor threads, message passing, compartilhamento de estado e os traits `Send` e `Sync`.

Já o capítulo 17 apresenta as abstrações que tornam async possível, principalmente `Future`, `async` e `await`, além de explicar como diferentes tarefas podem executar concorrentemente.

Para conhecer melhor o runtime que utilizaremos, vale consultar também o tutorial oficial do Tokio:

https://tokio.rs/tokio/tutorial

Não tentem implementar um runtime próprio, é muito trabalho e computação pesada, entender como o executor funciona conceitualmente já é suficiente para esta atividade.

# Projeto — Simulador de requisições concorrentes

Crie um programa que simula um sistema que realiza várias requisições a serviços externos.

A ideia é implementar duas versões do mesmo sistema: uma utilizando threads e outra utilizando programação assíncrona.

Não precisamos realizar requisições HTTP de verdade. Vamos simular o tempo de resposta de diferentes serviços utilizando operações de espera. O objetivo é entender como cada modelo coordena múltiplas tarefas.

Uma saída possível:

```text
SIMULADOR DE REQUISIÇÕES

Modo: async

Iniciando requisição 1: serviço de usuários
Iniciando requisição 2: serviço de pagamentos
Iniciando requisição 3: serviço de produtos
Iniciando requisição 4: serviço de autenticação

Requisição 2 concluída
Requisição 4 concluída
Requisição 1 concluída
Requisição 3 concluída

Resumo:
Requisições iniciadas: 4
Requisições concluídas: 4
Tempo total: 1200 ms
```

O formato exato da saída é livre, mas deve apresentar claramente quais tarefas foram executadas e quanto tempo o processamento levou.

### Modelagem

Cada requisição deve possuir um identificador, um serviço de destino e o tempo que a operação levará para responder.

### Requisitos

- Crie um vetor contendo pelo menos quatro requisições diferentes.
- Cada requisição deve possuir um tempo de resposta diferente.
- Implemente uma versão utilizando `std::thread`.
- Implemente outra versão utilizando `async`, `await` e Tokio.
- Na versão com threads, utilize `thread::spawn` para executar as requisições concorrentemente.
- Utilize channels para devolver os resultados das threads para a thread principal.
- Utilize `JoinHandle` para acompanhar a finalização das threads e tratar possíveis falhas.
- Na versão assíncrona, implemente uma função `async` responsável por executar cada requisição.
- Utilize `tokio::time::sleep` para simular as esperas sem bloquear o executor.
- Utilize `tokio::spawn` para iniciar múltiplas tasks.
- Aguarde todas as tasks e trate eventuais erros de execução.
- Meça o tempo total utilizando `std::time::Instant`.
- O programa deve permitir escolher qual implementação executar.
- Apresente um resumo com a quantidade de requisições iniciadas, concluídas e o tempo total.
- Não utilize `std::thread::sleep` dentro das operações assíncronas.
- Não utilize `unwrap()` ou `expect()` para tratar possíveis falhas.

### Interface

Uma sugestão é permitir a escolha do modo através de um argumento:

```bash
cargo run -- threads
```

Ou:

```bash
cargo run -- async
```

A implementação deve utilizar o mesmo conjunto de requisições nos dois modos, para permitir comparar os resultados.

Não é necessário implementar um sistema de entrada complexo, basta permitir a seleção da execução e documentar certinho.

### Dependência

Como o Rust não fornece um runtime assíncrono próprio, precisamos adicionar o Tokio ao `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

Essas features são suficientes para utilizar a macro `#[tokio::main]`, criar tasks e realizar esperas assíncronas.

### Desafios extras (opcionais)

- Implemente um limite de requisições simultâneas, impedindo que todas sejam iniciadas de uma vez.
- Adicione um tempo máximo de espera para cada requisição.
- Implemente uma política de retry, tentando novamente quando uma requisição falhar.
- Permita que o usuário escolha quantas requisições deseja simular e faça um teste de estresse.
- Implemente um contador compartilhado utilizando `Arc<Mutex<T>>` para registrar quantas requisições foram concluídas.
- Compare a execução sequencial, utilizando apenas uma operação por vez, com as duas implementações concorrentes.
- Adicione uma operação que realize um cálculo relativamente pesado. Implemente-a utilizando threads e depois experimente utilizar `tokio::task::spawn_blocking` para executá-la sem bloquear o runtime assíncrono.
- Implemente um conjunto fixo de workers, em vez de criar uma thread para cada requisição. Utilize channels para distribuir tarefas entre os workers.

## Entrega

```text
semana8/
└── simulador/
```

Dentro do seu diretório dessa semana.

O projeto deve poder ser executado normalmente utilizando:

```bash
cargo run -- threads
cargo run -- async
```

Antes de escrever código, pode ajudar desenhar o fluxo das requisições: quem inicia cada tarefa, quem executa o trabalho, como os resultados retornam e como sabemos quando todas as operações terminaram. Pense também em qual modelo faz mais sentido para cada tipo de trabalho. 

Também não tentem utilizar concorrência demais apenas porque aprenderam a fazer isso. Coordenar tarefas também possui custos e complexidade. Prefira código simples que você consiga explicar.
