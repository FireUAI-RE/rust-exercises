# Organização de código e Macros

Na semana passada, vimos como construir estruturas recursivas utilizando smart pointers e como navegar por elas utilizando pattern matching. Com isso, terminamos de abordar boa parte das features da linguagem, vocês já devem conseguir escrever quase qualquer programa a partir das ferramentas que aprenderam, talvez só falte obter um pouco mais de familiaridade. Agora, vamos começar a explorar algumas ferramentas que permitem organizar projetos maiores e reduzir a quantidade de código repetitivo que precisamos escrever.

O objetivo desta semana é entender como o sistema de crates e módulos funciona, aprender a controlar a visibilidade dos elementos de um programa, conhecer melhor a organização de projetos com Cargo e começar a escrever nossas próprias macros(outro nome pra magia negra) utilizando `macro_rules!`.

Módulos permitem dividir o programa em partes menores, controlar quais funcionalidades ficam disponíveis para outras partes e organizar melhor as responsabilidades, enquanto macros permitem escrever código que gera outros códigos, algo bastante útil quando queremos automatizar operações repetitivas ou criar pequenas abstrações na linguagem.

## Instruções Gerais

Como sempre:

- Crie projetos novos com `cargo new`.
- Organize o programa em módulos sempre que fizer sentido. Nesta semana, isso é especialmente importante!
- Não utilize crates externas.
- O programa deve compilar sem warnings do `cargo clippy` (os amarelos).
- Execute `cargo fmt` antes da entrega.
- Entradas inválidas fornecidas pelo usuário não devem causar `panic`.
- Não utilize `unwrap()` ou `expect()` para processar dados fornecidos pelo usuário.
- Não utilize `clone()` apenas para contornar problemas de borrowing.
- Não é necessário utilizar features mais avançadas, como macros procedurais, a não ser nos desafios opcionais.
- A organização do programa faz parte do exercício.
- Cada atividade indica os principais conceitos para que você possa revisar quando quiser.

# Organização de código

Até agora, mesmo os maiores programas que vocês fizeram foram bastante pequenos. Em geral, vocês podiam colocas todas as `struct`s, `enum`s e funções dentro de um mesmo `main.rs` e seguir em frente.

Isso funciona muito bem no começo, mas imagine um projeto com centenas de funções e dezenas de structs. Encontrar alguma coisa nesse bagunça seria bastante desagradável.

Além disso, nem todo código precisa ser acessível por todas as partes do programa. Imagine uma biblioteca que implementa um banco: quem utiliza essa biblioteca provavelmente precisa conseguir criar contas e consultar saldos, mas não deveria precisar conhecer os detalhes internos de como as transações são armazenadas, isso só ajuda a confundir e entender menos o funcionamento interno. Esse é o conceito de encapsulamento que vocês já viram, e eu tenho certeza que não preciso explicar porque tem uma API bem-documentada e estável é importante certo?

Vamos começar a entender como funciona essa organização

## Packages e Crates

Esses dois nomes são frequentemente confundidos, mas representam coisas diferentes.

Um **crate** é a menor unidade de código que o compilador Rust considera durante a compilação. Ele pode ser um programa executável (binary crate) ou uma biblioteca (library crate). Se você já teve problemas com o único defeito justificável de rust que é ter tempos de compilação lento, considere dividir seu projeto em várias crates, isso evita de recompilar partes do código em que você não mexeu e diminui o tempo de compilação. Isso é feito com *workspaces*, o que eu não vou entrar em detalhes, fica de pesquisa para o leitor :)

Já um **package** é uma unidade de organização gerenciada pelo Cargo, descrita por um arquivo `Cargo.toml`. Um package contém pelo menos um crate e pode conter vários.

Quando executamos:

```bash
cargo new my-project
```

O Cargo cria algo semelhante a:

```text
my-project/
├── Cargo.toml
└── src/
    └── main.rs
```

Nesse caso, temos um package contendo um binary crate.

O arquivo `src/main.rs` é chamado de *crate root*, ou seja, é o ponto de entrada da árvore de módulos desse crate.

Se criarmos também um `src/lib.rs`:

```text
my-project/
├── Cargo.toml
└── src/
    ├── main.rs
    └── lib.rs
```

Agora temos dois crates dentro do mesmo package:

- Um binary crate, que produz o executável.
- Um library crate, que pode ser utilizado por outros projetos (vira literalmente uma .so).

Um package pode ter no máximo um library crate, mas pode possuir vários binary crates. Para isso, basta colocar arquivos adicionais dentro de `src/bin/`.

Por exemplo:

```text
my-project/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── main.rs
    └── bin/
        ├── client.rs
        └── server.rs
```

Temos uma biblioteca e três executáveis.

O mais importante é entender que um crate não é necessariamente uma dependência externa, o nosso próprio projeto pode conter vários crates.

### E as dependências?

Quando adicionamos uma dependência no `Cargo.toml`, estamos dizendo ao Cargo que nosso projeto precisa de outro package para ser compilado.

Por exemplo:

```toml
[dependencies]
rand = "0.9"
```

O Cargo resolve a dependência, baixa o código necessário e disponibiliza o crate correspondente para o nosso projeto.

É assim que funciona a maior parte do ecossistema Rust: publicamos bibliotecas como crates e outros projetos podem utilizá-las como dependências.

O site [crates.io](https://crates.io/) é o principal registry público de crates da comunidade, se você desenvolver algo legal, pode publicar por lá!

## Modules

Agora chegamos à parte mais interessante.

Um módulo é uma forma de agrupar elementos relacionados dentro de um crate. Podemos colocar funções, structs, enums, traits, outros módulos e praticamente qualquer definição que faça sentido naquele contexto.

Por exemplo:

```rust
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() {}
    }
}
```

Aqui temos um módulo chamado `front_of_house`, que contém outro módulo chamado `hosting`.

Podemos imaginar a estrutura como uma árvore:

```text
crate
└── front_of_house
    └── hosting
        └── add_to_waitlist
```

É justamente por isso que o nome dessas estruturas é *module tree*.

### Caminhos

Para acessar um elemento dentro de um módulo, utilizamos caminhos, assim como fazemos com diretórios no sistema de arquivos.

Existem duas formas principais.

Um caminho absoluto começa na raiz do crate:

```rust
crate::front_of_house::hosting::add_to_waitlist
```

Já um caminho relativo começa no módulo atual:

```rust
front_of_house::hosting::add_to_waitlist
```

Também podemos utilizar `self` e `super`.

- `self` representa o módulo atual.
- `super` representa o módulo pai.

Por exemplo:

```rust
mod restaurant {
    fn helper() {}

    mod kitchen {
        fn prepare() {
            super::helper();
        }
    }
}
```

O `super` permite que `kitchen` acesse elementos do módulo imediatamente acima dele, respeitadas as regras de visibilidade.

É uma maneira bastante conveniente de evitar caminhos enormes quando estamos trabalhando dentro de módulos aninhados.

### Separando módulos em arquivos

Podemos separar cada módulo em um arquivo próprio.

Por exemplo:

```text
src/
├── main.rs
└── garden.rs
```

No `main.rs`:

```rust
mod garden;

fn main() {
    garden::plant();
}
```

E no `garden.rs`:

```rust
pub fn plant() {
    println!("Plantando!");
}
```

O `mod garden;` informa ao compilador que existe um módulo chamado `garden`, e ele procura sua implementação no arquivo correspondente.

Também podemos organizar módulos com submódulos:

```text
src/
├── main.rs
└── garden/
    ├── mod.rs
    └── vegetables.rs
```

O arquivo `garden/mod.rs` pode declarar:

```rust
pub mod vegetables;
```

E `vegetables.rs` contém a implementação:

```rust
pub struct Asparagus;
```

Existe também uma organização mais moderna, que dispensa o `mod.rs`:

```text
src/
├── main.rs
├── garden.rs
└── garden/
    └── vegetables.rs
```

Nesse caso, `garden.rs` declara `pub mod vegetables;`.

As duas formas são válidas, o importante é entender que a organização dos arquivos acompanha a árvore de módulos, isso ajuda a escolher os nomes das pastas por exemplo. 

## Visibilidade e `pub`

Até agora, vocês provavelmente perceberam que alguns dos nossos módulos e funções possuem `pub` e outros não.

Isso acontece porque Rust utiliza privacidade por padrão.

Um elemento declarado dentro de um módulo é privado, a menos que seja explicitamente marcado como público.

Por exemplo:

```rust
mod accounts {
    pub struct Account {
        pub name: String,
        balance: f64,
    }

    impl Account {
        pub fn new(name: String) -> Account {
            Account {
                name,
                balance: 0.0,
            }
        }

        pub fn balance(&self) -> f64 {
            self.balance
        }
    }
}
```

Aqui temos uma `struct` pública, mas nem todos os seus campos são públicos.

Podemos criar uma conta e consultar seu saldo, mas não podemos modificar `balance` diretamente de fora do módulo.

Essa é uma característica bastante importante para encapsulamento: podemos disponibilizar as operações que fazem sentido sem expor todos os detalhes internos da implementação e correr o risco do seu coleguinha estragar sua função muito bem codada.

Repare que `pub` precisa ser aplicado separadamente aos campos. Tornar uma struct pública não torna automaticamente todos os seus campos públicos. Por outro lado, no caso de enums públicos suas variantes também são públicas.

### Níveis de visibilidade

Além de simplesmente escrever `pub`, existem outras formas interessantes:

- `pub`: torna o elemento acessível fora do módulo, respeitando a visibilidade de todos os módulos no caminho.
- `pub(crate)`: torna o elemento acessível em qualquer parte do crate atual, mas não por outros crates.
- `pub(super)`: torna o elemento acessível pelo módulo pai e seus descendentes.
- `pub(in path)`: restringe a visibilidade a determinado módulo e seus descendentes.

Por exemplo:

```rust
mod internal {
    pub(crate) fn helper() {
        println!("Disponível no crate inteiro");
    }
}
```

Essa função pode ser utilizada em outros módulos do mesmo crate, mas não estará disponível para projetos externos que utilizarem nossa biblioteca.

É uma maneira interessante de controlar o que realmente faz parte da API pública do programa.

### `use`

Imaginem que precisamos utilizar uma função em um caminho bastante longo:

```rust
crate::front_of_house::hosting::add_to_waitlist();
```

Podemos utilizar `use` para trazer esse caminho para o escopo:

```rust
use crate::front_of_house::hosting;

fn main() {
    hosting::add_to_waitlist();
}
```

Também podemos importar diretamente um elemento:

```rust
use crate::front_of_house::hosting::add_to_waitlist;

fn main() {
    add_to_waitlist();
}
```

`use` não torna um elemento público, ele apenas cria um atalho para um caminho dentro do escopo atual.

Quando queremos disponibilizar esse caminho para quem utiliza nossa biblioteca, podemos utilizar `pub use`:

```rust
pub use crate::front_of_house::hosting::add_to_waitlist;
```

Isso se chama *re-export*.

É bastante útil quando queremos reorganizar internamente nossa biblioteca sem obrigar os usuários a conhecer toda a estrutura de módulos que pode ser muito profunda.

Também podemos importar múltiplos elementos de uma vez:

```rust
use std::collections::{HashMap, HashSet, VecDeque};
```

Ou utilizar um alias:

```rust
use std::collections::HashMap as Map;
```

Existe ainda a possibilidade de importar todos os elementos públicos de um módulo utilizando `*`:

```rust
use std::collections::*;
```

Mas cuidado com isso. Importar tudo pode deixar o código mais difícil de entender e provocar conflitos de nomes. Em geral, prefiram importar explicitamente o que realmente utilizam.

### Separando biblioteca e executável

Uma boa prática bastante comum em projetos Rust é separar a lógica do programa da interface que o executa.

Por exemplo:

```text
my-project/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── main.rs
```

O `lib.rs` concentra a biblioteca:

```rust
pub fn calculate() -> i32 {
    42
}
```

E o `main.rs` utiliza essa biblioteca:

```rust
use my_project::calculate;

fn main() {
    println!("{}", calculate());
}
```

Repare que o executável utiliza o library crate como se fosse uma dependência externa.

Essa separação é interessante porque facilita testes, reutilização e manutenção. A lógica principal não precisa conhecer a interface do terminal, por exemplo.

É um padrão que vocês vão encontrar bastante em projetos reais, é muito dificil não ter um `lib.rs` em qualquer projeto grande.

# Macros

Tremam de medo, esse assunto é o que temos mais próximo de ocultismo dentro da linguagem.

Vocês já utilizaram macros inúmeras vezes sem necessariamente perceber o que estava acontecendo:

```rust
println!("Olá!");
vec![1, 2, 3];
format!("Olá, {}", "Rust");
```

O `!` indica que estamos chamando uma macro, e não uma função normal.

Mas por que precisaríamos de macros se já temos funções?

## Macros versus funções

Uma função recebe argumentos de determinados tipos, executa uma implementação e devolve um resultado.

Uma macro trabalha de maneira diferente: **ela recebe código e gera outro código.**

Isso é chamado de *metaprogramação*.

A ideia é permitir que o programador escreva uma implementação genérica de código que será expandida durante a compilação.

Existem algumas diferenças importantes:

- Uma função possui uma assinatura com tipos e quantidade de parâmetros definidos.
- Em contraste, um macro pode aceitar diferentes quantidades de argumentos e padrões de entrada.
- Um macro pode gerar funções, implementar traits e produzir outros elementos de código.
- Um macro é expandida durante a compilação, e não executada como uma função normal em runtime.

Por outro lado, macros são (muito) mais complexos de escrever, ler e depurar. Não significa que devemos transformar todas as nossas funções em macros, mas saber usar macros pode melhorar muito sua vida. Ainda assim, utilizem funções sempre que elas forem suficientes.

Em Rust, existem duas grandes categorias de macros: declarativas e procedurais.

Vamos começar pelas declarativas.

## `macro_rules!`

As macros declarativas são definidas utilizando `macro_rules!`.

Sua sintaxe lembra bastante um `match`: descrevemos alguns padrões de entrada e associamos cada um deles a um bloco de código que será gerado.

Vejam um exemplo:

```rust
macro_rules! greet {
    () => {
        println!("Olá!");
    };
}

fn main() {
    greet!();
}
```

Aqui definimos uma macro chamada `greet`, que não recebe nenhum argumento e simplesmente gera uma chamada para `println!`.

Podemos também receber argumentos:

```rust
macro_rules! greet {
    ($name:expr) => {
        println!("Olá, {}!", $name);
    };
}

fn main() {
    greet!("Nathan");
}
```

A parte interessante é o `$name:expr`.

Estamos declarando uma variável da macro chamada `name`, que captura uma expressão Rust (`expr`) fornecida na chamada.

O conteúdo capturado será utilizado no código gerado.

Isso não é o mesmo pattern matching que vimos na semana passada: aqui estamos comparando a estrutura dos *tokens de código* fornecidos à macro, e não valores em runtime.

### Fragment Specifiers

O que vem depois dos dois pontos é chamado de *fragment specifier*. Ele determina qual tipo de construção da linguagem queremos capturar.

Alguns dos mais importantes:

| Specifier | O que captura |
|---|---|
| `expr` | Uma expressão. |
| `ident` | Um identificador, como o nome de uma variável ou função. |
| `ty` | Um tipo. |
| `literal` | Um literal, como `42` ou `"Olá"`. |
| `item` | Um item Rust, como uma função ou struct. |
| `block` | Um bloco de código. |
| `path` | Um caminho, como `std::collections::HashMap`. |
| `tt` | Um token ou grupo de tokens. |

Não precisam decorar todos agora, o importante é saber que existem diferentes maneiras de capturar diferentes do código.

Por exemplo, podemos criar uma macro que define uma função com determinado nome:

```rust
macro_rules! make_function {
    ($name:ident) => {
        fn $name() {
            println!("Função gerada!");
        }
    };
}

make_function!(hello);

fn main() {
    hello();
}
```

A chamada da macro gera uma função chamada `hello`.

Não existe nenhuma execução dinâmica de código aqui. A função já existe quando o programa é compilado.

## Repetições

Macros podem receber uma quantidade variável de argumentos.

Lembram do `vec!`? Como conseguimos passar um, dois, três ou cinquenta elementos para ele?

Uma implementação simplificada poderia ser:

```rust
macro_rules! my_vec {
    ($($element:expr),* $(,)?) => {
        {
            let mut result = Vec::new();

            $(
                result.push($element);
            )*

            result
        }
    };
}

fn main() {
    let numbers = my_vec![1, 2, 3, 4, 5];

    println!("{:?}", numbers);
}
```

Sim, usamos regex, eu sei que parece um pouco assustador, mas vamos entender cada parte.

`$($element:expr),*` significa que queremos capturar zero ou mais expressões, separadas por vírgulas.

O `*` representa zero ou mais repetições.

Já `$(,)?` permite uma vírgula opcional no final, como acontece no `vec!` convencional.

Dentro do código gerado, temos:

```rust
$(
    result.push($element);
)*
```

Esse bloco é repetido uma vez para cada expressão capturada.

Assim, quando chamamos:

```rust
my_vec![10, 20, 30];
```

O código gerado fica conceitualmente próximo de:

```rust
{
    let mut result = Vec::new();

    result.push(10);
    result.push(20);
    result.push(30);

    result
}
```

Vejam o nível de abstração que chegamos: estamos escrevendo código que escreve código.

Além do `*`, existem outros dois operadores interessantes:

- `+`: uma ou mais repetições.
- `?`: zero ou uma repetição.

Esses operadores permitem criar padrões bastante flexíveis.

### Múltiplos padrões

Assim como `match`, uma macro pode aceitar mais de um padrão de entrada.

Por exemplo:

```rust
macro_rules! greet {
    () => {
        println!("Olá, mundo!");
    };

    ($name:expr) => {
        println!("Olá, {}!", $name);
    };
}

fn main() {
    greet!();
    greet!("Nathan");
}
```

Dependendo da entrada, uma implementação diferente será gerada.

Isso é bastante útil quando queremos oferecer diferentes formas de utilizar um mesmo macro.

### Exportando macros

Quando definimos uma macro dentro de um projeto, ela pode ser utilizada dentro do escopo apropriado.

Mas e se quisermos disponibilizá-la para outros crates?

Podemos utilizar `#[macro_export]`:

```rust
#[macro_export]
macro_rules! greet {
    ($name:expr) => {
        println!("Olá, {}!", $name);
    };
}
```

Isso disponibiliza a macro na raiz do crate, permitindo que outros projetos a utilizem.

Por exemplo, se nossa biblioteca se chama `my_library`:

```rust
my_library::greet!("Rust");
```

Existe um detalhe adicional chamado `$crate`, que é bastante útil quando uma macro exportada precisa acessar outros elementos da biblioteca em que foi definida.

Por exemplo:

```rust
#[macro_export]
macro_rules! make_vec {
    ($($element:expr),* $(,)?) => {{
        let mut result = $crate::Vec::new();

        $(
            result.push($element);
        )*

        result
    }};
}
```

O `$crate` representa o crate em que a macro foi definida, mesmo quando ela é utilizada por outro projeto.

É uma maneira de evitar problemas com caminhos e nomes quando macros são reutilizadas externamente.

## Macros procedurais

Até agora, vimos macros declarativas, mas elas não são a única forma de metaproprogramação disponível no Rust.

Existem três tipos de macros procedurais:

**1. Derive macros**

São aquelas que encontramos com `#[derive(...)]`.

```rust
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
}
```

Elas geram implementações de traits automaticamente a partir da estrutura que receberam.

**2. Attribute-like macros**

Permitem definir atributos próprios, semelhantes aos atributos que já conhecemos:

```rust
#[some_attribute]
fn my_function() {
    // ...
}
```

**3. Function-like procedural macros**

Possuem aparência de chamadas de macros convencionais, mas trabalham com os tokens de entrada para gerar código:

```rust
some_macro!(struct User { name: String });
```

A diferença é que, internamente, elas podem analisar e transformar a estrutura sintática do código recebido.

### Como funcionam?

Macros procedurais recebem um `TokenStream` e devolvem outro `TokenStream`, que será incorporado ao código durante a compilação.

Diferentemente de `macro_rules!`, elas permitem manipular o código de maneira programática, geralmente utilizando bibliotecas como `syn` e `quote`.

Existe uma exigência importante: macros procedurais precisam ser definidas em um crate próprio, configurado como `proc-macro`.

Isso torna sua implementação significativamente mais complexa e por isso está fora do escopo do que eu quero passar com Rust aqui.

Por enquanto, não vamos implementar nenhum, quero que vocês apenas reconheçam a diferença entre macros declarativas e procedurais e entendam de onde vem o poder de `derive`.

Se quiserem conhecer mais, o próprio Rust Book possui um exemplo completo de implementação de uma derive macro.

# Juntando tudo

Imagine que estamos construindo uma biblioteca que oferece diversas funcionalidades. Podemos separar cada responsabilidade em módulos, controlar quais elementos são públicos e disponibilizar macros para facilitar a utilização dessa biblioteca.

Por exemplo, uma biblioteca de logging poderia ser organizada assim:

```text
src/
├── lib.rs
├── logger.rs
├── level.rs
└── macros.rs
```

`logger.rs` implementaria o armazenamento e gerenciamento das mensagens.

`level.rs` definiria um enum com os níveis de severidade.

`macros.rs` disponibilizaria macros para registrar mensagens de diferentes níveis.

O `lib.rs` seria responsável por organizar esses módulos e expor a interface pública.

Essa organização permite que quem utiliza a biblioteca não precise conhecer seus detalhes internos.

É justamente o tipo de estrutura que vamos implementar no projeto desta semana.

## Exercícios de Fixação

Esses são para treinar sua mente e te colocar para pensar, não precisa entregar. Façam os que sentirem que vão te ajudar.

### 1. Package ou Crate?

Explique a diferença entre os conceitos e responda:

a) O que é criado quando executamos `cargo new my-project`?

b) Qual é a função de `src/main.rs`?

c) Qual é a função de `src/lib.rs`?

d) Um package pode ter vários binary crates?

e) Um package pode ter dois library crates?

f) Qual é a diferença entre uma dependência externa e um módulo do próprio projeto?

### 2. Caminhos e módulos

Considere:

```rust
mod user {
    mod account {
        pub fn balance() -> u32 {
            100
        }
    }
}
```

a) Podemos acessar `user::account::balance()` diretamente de `main`?

b) O que precisamos modificar para permitir esse acesso?

c) Qual a diferença entre tornar um módulo público e tornar uma função pública?

d) Qual é a diferença entre `crate::` e `super::`?

### 3. Compila? Explique.

a)

```rust
mod database {
    pub struct User {
        name: String,
        pub age: u32,
    }
}

fn main() {
    let user = database::User {
        name: String::from("Nathan"),
        age: 20,
    };
}
```

b)

```rust
mod first {
    pub fn hello() {}
}

mod second {
    fn execute() {
        first::hello();
    }
}

fn main() {
    second::execute();
}
```

c)

```rust
mod first {
    pub fn hello() {}
}

mod second {
    use crate::first::hello;

    pub fn execute() {
        hello();
    }
}
```

Se não compilar, corrija o código mudando o mínimo possível.

### 4. Organizando módulos

Temos o seguinte programa:

```rust
struct User {
    name: String,
    age: u32,
}

fn create_user(name: String, age: u32) -> User {
    User { name, age }
}

fn print_user(user: &User) {
    println!("{} ({})", user.name, user.age);
}

fn main() {
    let user = create_user(String::from("Nathan"), 20);

    print_user(&user);
}
```

Reorganize esse programa em pelo menos dois módulos:

- `user`, responsável pela struct e suas operações.
- `main`, responsável por executar o programa.

Coloque cada módulo em seu próprio arquivo.

### 5. Entenda uma macro

Considere:

```rust
macro_rules! repeat {
    ($value:expr) => {
        println!("{}", $value);
        println!("{}", $value);
    };
}

fn main() {
    repeat!(42);
}
```

a) Quantas vezes o código será impresso?

b) Em qual momento o código da macro é expandido?

c) Qual é a diferença entre uma macro e uma função?

d) Por que não podemos simplesmente utilizar uma função para substituir todas as macros?

### 6. Implemente uma macro

Crie uma macro chamada `my_vec!` que receba uma quantidade variável de expressões e produza um `Vec` contendo todos os valores.

Por exemplo:

```rust
let numbers = my_vec![1, 2, 3, 4];

let names = my_vec!["Nathan", "Lior", "Natália"];
```

Permita também uma vírgula opcional no final.

Não utilize o `vec!` original na implementação.

### 7. Gere código

Crie uma macro chamada `create_function!` que receba um identificador e gere uma função com esse nome.

Por exemplo:

```rust
create_function!(hello);

fn main() {
    hello();
}
```

A função gerada deve imprimir alguma mensagem.

Pesquise qual fragment specifier permite capturar nomes de funções.

### 8. Repetições

Considere a macro:

```rust
macro_rules! print_all {
    ($($value:expr),*) => {
        $(
            println!("{}", $value);
        )*
    };
}
```

a) O que significa o `*`?

b) O que aconteceria se substituíssemos por `+`?

c) Qual é a diferença entre `$($value:expr),*` e `$($value:expr),+`?

d) Modifique a macro para receber também uma vírgula opcional no final.

## Aprofundamento

Caso queiram se aprofundar mais, leiam os capítulos 7 e 20 do livro *The Rust Programming Language*:

- Capítulo 7, packages, crates e modules: https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
- Capítulo 20, macros: https://doc.rust-lang.org/book/ch20-05-macros.html

O capítulo 7 é especialmente importante para entender como organizar projetos maiores e controlar a interface pública das bibliotecas.

Já o capítulo 20 possui bastante conteúdo sobre macros declarativas e procedurais. Foquem principalmente em `macro_rules!`, fragment specifiers e repetições.

Não tentem implementar procedural macros agora. Entender como elas funcionam já é suficiente.

# Projeto — Mini Logger

Novamente dei spoiler nos exemplos.

Crie uma pequena biblioteca de logging em Rust, acompanhada de um programa demonstrativo que a utiliza.

A ideia é implementar um sistema simples de registro de mensagens, com diferentes níveis de severidade, e disponibilizar uma interface conveniente através de macros próprias.

Uma saída possível:

```text
[INFO] Servidor iniciado na porta 8080
[WARNING] Uso de memória elevado: 85%
[ERROR] Falha ao conectar com o banco
[INFO] Conexão restabelecida
```

O formato exato é livre, mas deve ser possível identificar o nível e o conteúdo de cada mensagem.

### Organização do projeto

Diferentemente das atividades anteriores, este projeto deve possuir um library crate e um binary crate.

A estrutura inicial deve ser semelhante a:

```text
mini-logger/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── main.rs
    ├── level.rs
    ├── entry.rs
    ├── logger.rs
    └── macros.rs
```

O `lib.rs` deve organizar os módulos e disponibilizar a interface pública da biblioteca.

O `main.rs` deve apenas utilizar a biblioteca e demonstrar seu funcionamento.

Os demais arquivos devem conter suas respectivas implementações.

### Requisitos

- Crie um enum `LogLevel` com pelo menos `Info`, `Warning` e `Error`.
- Crie uma struct `LogEntry` que represente uma mensagem registrada, contendo seu nível e conteúdo.
- Crie uma struct `Logger` que armazene as mensagens em um `Vec`.
- Separe as implementações em módulos distintos.
- Utilize `lib.rs` para organizar e disponibilizar a interface pública da biblioteca.
- Utilize `main.rs` como consumidor dessa biblioteca.
- Os campos internos das structs não devem ser públicos sem necessidade. Exponha métodos para acessar as informações.
- Implemente uma operação para registrar novas mensagens.
- Implemente uma operação para consultar todas as mensagens registradas.
- Implemente `Display` para `LogLevel`, produzindo os nomes dos níveis em maiúsculas.
- Crie uma macro `log!` que receba um logger, um nível e uma mensagem formatada e encapsule a lógica de logar algo.
- A macro deve aceitar argumentos variáveis para formatação, ou seja, ter funcionamento como `println!`.
- Crie macros auxiliares `info!`, `warning!` e `error!`, que utilizem `log!` internamente.
- Utilize `#[macro_export]` para disponibilizar as macros.
- Organize a implementação das macros em um módulo próprio.
- Utilize `$crate` quando necessário para referenciar elementos da biblioteca dentro das macros.
- Demonstre que as macros podem ser utilizadas pelo binary crate sem precisar conhecer a implementação interna da biblioteca.

Uma possível utilização:

```rust
let mut logger = Logger::new();

info!(logger, "Servidor iniciado na porta {}", 8080);

warning!(logger, "Uso de memória elevado: {}%", 85);

error!(logger, "Falha ao conectar com o banco");
```

A ideia é que cada macro seja apenas uma interface conveniente para a operação de logging implementada pela biblioteca.

**Não implemente o sistema de logging inteiro dentro das macros.** A lógica deve continuar em funções e métodos normais. As macros devem apenas facilitar a utilização dessa API.

### Desafios extras (opcionais)

- Implemente um filtro para mostrar apenas mensagens de determinado nível.
- Adicione um nível `Debug`.
- Permita que o usuário escolha se deseja imprimir as mensagens imediatamente ou apenas armazená-las.
- Crie uma macro que permita registrar mensagens com informações adicionais, como módulo ou nome do arquivo.

## Entrega

```text
semana7/
└── mini-logger/
    ├── Cargo.toml
    └── src/
        ├── lib.rs
        ├── main.rs
        ├── level.rs
        ├── entry.rs
        ├── logger.rs
        └── macros.rs
```

Dentro do seu diretório dessa semana.

O projeto deve poder ser executado normalmente utilizando `cargo run`.

Antes de escrever código, pode ajudar desenhar a árvore de módulos no papel: onde ficam as estruturas, quais funções precisam ser públicas e o que deve permanecer como implementação interna.

Pense também no que realmente precisa ser um macro. Não transforme operações simples em macros apenas porque agora vocês aprenderam a escrevê-los, eles costumam precisar de BEM mais trabalho.

Não invente moda tentando buscar a solução mais curta ou mais sofisticada. Prefira código simples que você consiga explicar.
