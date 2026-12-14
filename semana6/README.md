# Smart Pointers e Pattern Matching

O objetivo desta semana é entender como Rust permite construir estruturas recursivas, compartilhar ownership entre diferentes partes de um programa e modificar dados mesmo quando temos múltiplas referências. Também vamos aprofundar o funcionamento de patterns, que já encontramos algumas vezes com `match`, mas que são muito mais poderosos do que parecem.

Esses conceitos estão bastante relacionados. Smart pointers permitem construir estruturas como árvores e grafos, enquanto pattern matching permite navegar por essas estruturas e extrair informações delas. É justamente essa combinação que veremos no projeto desta semana.

## Instruções Gerais

Como sempre:

- Crie projetos novos com `cargo new`.
- Organize o programa em funções e módulos sempre que fizer sentido.
- Não utilize crates externas.
- O programa deve compilar sem warnings do `cargo clippy` (os amarelos).
- Execute `cargo fmt` antes da entrega.
- Entradas inválidas fornecidas pelo usuário não devem causar `panic`.
- Não utilize `unwrap()` ou `expect()` para processar dados fornecidos pelo usuário.
- Não utilize `clone()` apenas para contornar problemas de borrowing.
- Não é necessário utilizar macros ou outras features mais avançadas, fica a seu critério.
- A organização do programa faz parte do exercício.
- Cada atividade indica os principais conceitos para que você possa revisar quando quiser.

# Pattern Matching

Na semana 3, já encontramos o `match` e vimos como ele consegue verificar todas as variantes de um `enum`, além de acessar os dados guardados em cada uma delas. Porém, o `match` é apenas um dos locais onde podemos usar pattern matching.

Um pattern é uma expressão que descreve a estrutura que esperamos encontrar em determinado valor, podemos utilizá-lo para verificar se um valor possui determinada forma e, ao mesmo tempo, extrair partes dele.

## Destructuring

Lembram que uma `struct` agrupa vários campos? Podemos utilizar patterns para extrair esses campos de uma vez só:

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let point = Point { x: 10, y: 20 };

    let Point { x, y } = point;

    println!("{x}, {y}");
}
```

Em vez de acessar `point.x` e `point.y` separadamente, estamos descrevendo a estrutura que esperamos encontrar e extraindo os campos diretamente.

Isso funciona também com tuples:

```rust
let coordinates = (10, 20, 30);

let (x, y, z) = coordinates;
```

E, naturalmente, podemos combinar estruturas:

```rust
struct Point {
    x: i32,
    y: i32,
}

let ((feet, inches), Point { x, y }) =
    ((3, 10), Point { x: 5, y: 8 });
```

Talvez um pouco feio, mas absolutamente compacto.

Repare que não estamos criando nenhuma funcionalidade nova, estamos apenas utilizando uma sintaxe que permite distribuir valores de uma `struct` em variáveis.

Porém, como com grandes poderes vem grandes responsabilidades, precisamos prestar atenção ao ownership ao utilizar pattern matching. Se desconstruirmos um valor por propriedade, seus campos podem ser movidos, por isso, podemos também trabalhar com referências:

```rust
let point = Point { x: 10, y: 20 };

let Point { x, y } = &point;

println!("{x}, {y}");
```

Nesse caso, `x` e `y` são referências aos campos originais.

### Destructuring em enums

A mesma ideia funciona com enums, inclusive quando eles possuem estruturas aninhadas:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn process(message: Message) {
    match message {
        Message::Quit => println!("Saindo"),
        Message::Move { x, y } => {
            println!("Movendo para {x}, {y}");
        }
        Message::Write(text) => println!("Texto: {text}"),
        Message::ChangeColor(r, g, b) => {
            println!("RGB: {r}, {g}, {b}");
        }
    }
}
```

Já conhecemos esse comportamento, mas agora podemos entender melhor o que está acontecendo: cada braço do `match` possui um pattern que descreve a estrutura esperada.

Podemos inclusive aninhar diferentes enums:

```rust
enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}

enum Message {
    ChangeColor(Color),
}

fn process(message: Message) {
    match message {
        Message::ChangeColor(Color::Rgb(r, g, b)) => {
            println!("RGB: {r}, {g}, {b}");
        }
        Message::ChangeColor(Color::Hsv(h, s, v)) => {
            println!("HSV: {h}, {s}, {v}");
        }
    }
}
```

Veja como conseguimos descrever estruturas inteiras em uma única expressão, isso é especialmente útil quando começamos a trabalhar com árvores e outras estruturas recursivas.

## Ignorando valores

Nem sempre queremos extrair todos os campos de uma estrutura.

Podemos utilizar `_` para ignorar um valor:

```rust
let numbers = (1, 2, 3);

let (first, _, third) = numbers;
```

Também podemos ignorar campos de uma struct:

```rust
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

let point = Point {
    x: 10,
    y: 20,
    z: 30,
};

let Point { x, .. } = point;
```

O `..` indica que não estamos interessados nos demais campos.

É importante diferenciar `_` de nomes como `_value`: o primeiro ignora completamente o valor, enquanto o segundo cria uma variável, apenas sinalizando que ela não será utilizada.

Isso faz diferença especialmente com ownership, porque `let _ = value` não se comporta exatamente como `let _value = value` em todos os casos, já que no último de fato tem um valor sendo movido.

## Múltiplos padrões e ranges

Já encontramos a possibilidade de utilizar `|` dentro de um `match`:

```rust
match number {
    1 | 3 | 5 => println!("ímpar"),
    2 | 4 | 6 => println!("par"),
    _ => println!("Não sei contar"),
}
```

Também podemos utilizar intervalos:

```rust
match number {
    0..=9 => println!("um dígito"),
    10..=99 => println!("dois dígitos"),
    _ => println!("exagerado"),
}
```

O `..=` indica um intervalo inclusivo, por padrão, `0..n` não inclui `n`.

Esses patterns são especialmente úteis quando precisamos verificar várias possibilidades de maneira concisa.

## Match Guards

Uma outra funcionalidade interessante é a possibilidade de adicionar uma condição a um braço do `match`.

Isso se chama *match guard*:

```rust
fn describe(number: i32) {
    match number {
        n if n < 0 => println!("negativo"),
        n if n == 0 => println!("zero"),
        n if n % 2 == 0 => println!("positivo e par"),
        n => println!("positivo e ímpar: {n}"),
    }
}
```

A expressão `if` depois do pattern é uma condição adicional que precisa ser verdadeira para que aquele braço seja escolhido.

Isso permite combinar a estrutura do pattern com condições mais complexas, sem precisar criar vários `if` dentro dos braços.

Também é possível utilizar o valor capturado pelo pattern na condição:

```rust
match number {
    n @ 1..=10 => println!("{n} está entre 1 e 10"),
    _ => println!("fora do intervalo"),
}
```

Essa é a função do `@`: ele permite testar se um valor corresponde a determinado pattern e, simultaneamente, guardar esse valor em uma variável.

## `if let` e `while let`

Lembram que anteriormente vimos `if let` como uma maneira de evitar escrever um `match` inteiro quando só nos interessa uma variante?

Agora sabemos que isso também faz parte do pattern matching:

```rust
let value = Some(42);

if let Some(number) = value {
    println!("{number}");
}
```

Podemos também combinar diferentes condições:

```rust
if let Some(number) = value {
    println!("Existe um valor: {number}");
} else {
    println!("vazio");
}
```

Outra construção interessante é o `while let`, que executa enquanto determinado pattern continuar correspondendo ao valor:

```rust
let mut stack = vec![1, 2, 3];

while let Some(number) = stack.pop() {
    println!("{number}");
}
```

O loop continua enquanto `pop()` devolver `Some`. Quando o vetor estiver vazio, receberemos `None` e a condição deixará de corresponder.

É uma maneira bastante conveniente de trabalhar com estruturas que possuem uma sequência de valores opcionais.

## `let else`

Agora chegamos a uma construção que merece ser apresentada separadamente.

Às vezes queremos extrair determinado valor utilizando um pattern, mas não queremos escrever um `match` inteiro:

```rust
fn process(value: Option<i32>) {
    let number = match value {
        Some(number) => number,
        None => return,
    };

    println!("{number}");
}
```

Podemos simplificar isso com `let else`:

```rust
fn process(value: Option<i32>) {
    let Some(number) = value else {
        return;
    };

    println!("{number}");
}
```

A ideia é simples: tentamos casar o valor com o pattern, caso não seja possível, executamos o bloco `else`, que obrigatoriamente precisa divergir, ou seja, encerrar aquele fluxo de execução.

Podemos utilizar `return`, `break`, `continue` ou `panic!`, por exemplo.

É bastante útil para validar pré-condições no início de uma função sem precisar identar o código todo.

## Patterns refutáveis e irrefutáveis

Existe uma distinção importante entre dois tipos de patterns:

- **Irrefutáveis:** sempre correspondem ao valor recebido.
- **Refutáveis:** podem não corresponder ao valor recebido.

Por exemplo:

```rust
let number = 42;
```

O pattern `number` é irrefutável: ele aceita qualquer valor.

Já:

```rust
if let Some(value) = optional {
    println!("{value}");
}
```

O pattern `Some(value)` é refutável, porque existe a possibilidade de o valor ser `None`.

Isso explica por que o seguinte código não compila:

```rust
let optional = Some(42);

let Some(number) = optional;
```

O compilador não permite utilizar um pattern refutável em um `let` comum, porque não existe tratamento para o caso em que ele não corresponda.

Precisamos utilizar uma construção que trate as duas possibilidades, como `match` ou `let else`.

# Smart Pointers

Agora vamos para o segundo tópico que causa muita confusão e a piada de implementar uma lista duplamente ligada em Rust.

Vou pular a explicação do que é um ponteiro, vocês já sabem.

Uma referência (`&`) é um exemplo de ponteiro. Entretanto, referências apenas emprestam dados: elas não possuem ownership sobre aquilo que apontam, não são variáveis completas.

Smart pointers são estruturas de dados que se comportam como ponteiros, mas oferecem funcionalidades adicionais. Diferentemente de referências comuns, muitos deles possuem ownership sobre os dados aos quais apontam.

Em Rust, os smart pointers normalmente são implementados utilizando structs e traits como `Deref` e `Drop`.

Vamos conhecer os principais.

## `Box<T>`

O `Box<T>` é provavelmente o smart pointer mais simples e mais usado.

Ele permite armazenar um valor no heap, enquanto a variável que possui o `Box` mantém um ponteiro para esse valor.

```rust
fn main() {
    let number = Box::new(42);

    println!("{number}");
}
```

O número `42` está armazenado na heap, enquanto `number` contém o ponteiro para ele.

Quando o `Box` deixa de existir, o valor apontado também é liberado automaticamente.

Mas por que utilizar isso em vez de simplesmente declarar uma variável normal?

Existem algumas situações bastante interessantes.

### Tipos recursivos

Lembram dos enums? Existe um problema quando tentamos criar um tipo que contém uma instância dele mesmo:

```rust
enum List {
    Cons(i32, List),
    Nil,
}
```

Isso não compila.

O problema é que o compilador precisa saber o tamanho de cada tipo durante a compilação. Entretanto, nesse exemplo, uma instância de `List` poderia conter outra instância de `List`, que poderia conter outra, e assim infinitamente, logo, impossível saber o tamanho.

Como determinar o tamanho de uma estrutura que potencialmente possui tamanho infinito?

Podemos resolver isso utilizando `Box`:

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
```

Agora o tamanho de `List` é conhecido: precisamos armazenar um `i32` e um ponteiro para outro `List`.

Não importa quantos elementos existam na lista, o tamanho do ponteiro continua sendo conhecido.

Podemos construir uma lista dessa maneira:

```rust
use List::{Cons, Nil};

fn main() {
    let list = Cons(
        1,
        Box::new(Cons(
            2,
            Box::new(Cons(3, Box::new(Nil))),
        )),
    );
}
```

Esse é um exemplo clássico de estrutura recursiva. Obviamente, em geral essa não é a forma como construímos uma lista, ela é bem feia.

Percebam como `Box` e enums se complementam: o enum representa os diferentes estados da estrutura, enquanto o `Box` permite que ela tenha tamanho recursivo.

## `Deref`

Agora precisamos entender por que conseguimos utilizar um `Box` praticamente como se fosse uma referência comum.

Isso acontece por causa do trait `Deref`.

Esse trait permite definir como o operador `*` deve acessar o valor apontado por uma estrutura:

```rust
let number = Box::new(42);

println!("{}", *number);
```

Nesse caso, o `*` está desreferenciando o ponteiro, conforme vocês já estão acostumados.

Mas existe uma funcionalidade ainda mais interessante: o Rust possui um mecanismo chamado *deref coercion*.

Isso significa que, em determinados contextos, o compilador converte automaticamente referências para tipos que implementam `Deref`.

Por exemplo:

```rust
fn print_number(number: &i32) {
    println!("{number}");
}

fn main() {
    let number = Box::new(42);

    print_number(&number);
}
```

A função espera uma referência para `i32`, mas estamos passando uma referência para `Box<i32>`, o compilador consegue realizar essa conversão automaticamente.

Isso evita que precisemos escrever `*` o tempo inteiro e permite que smart pointers sejam utilizados de maneira bastante natural.

## `Drop`

Outro trait importante é `Drop`.

Ele permite definir o que acontece quando uma instância de determinado tipo deixa de existir.

Por exemplo:

```rust
struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Liberando {}", self.name);
    }
}

fn main() {
    let first = Resource {
        name: String::from("Primeiro"),
    };

    let second = Resource {
        name: String::from("Segundo"),
    };

    println!("Programa executando");
}
```

Quando as variáveis deixam de existir, o Rust executa automaticamente o método `drop`.

A saída será semelhante a:

```text
Programa executando
Liberando Segundo
Liberando Primeiro
```

Repare que, assim como no C++, os valores são destruídos na ordem inversa à criação.

Isso é bastante útil para liberar recursos, fechar arquivos, encerrar conexões e realizar outras operações de limpeza de memória.

Se precisarmos liberar um valor antes do fim do escopo, podemos utilizar:

```rust
std::mem::drop(second);
```

Não podemos chamar diretamente o método `drop` de uma instância para realizar essa operação antecipadamente. Utilizamos a função `std::mem::drop`, que consome o valor.

## `Rc<T>`

Até agora, vimos ponteiros que possuem um único owner. Mas e quando precisamos que diferentes partes do programa sejam donas do mesmo valor? Por exemplo, e se precisarmos implementar uma lista duplamente encadeada em que cada nó é apontado pelo anterior e pelo seguinte? Qual deles é o dono?

Imagine também uma estrutura de grafo: diferentes nós podem apontar para um mesmo nó, e queremos que ele continue existindo enquanto alguma parte do grafo ainda o utiliza.

O ownership tradicional não permite simplesmente entregar a propriedade do mesmo valor para várias variáveis.

É aqui que entra o `Rc<T>`, abreviação de *Reference Counted*.

```rust
use std::rc::Rc;

fn main() {
    let first = Rc::new(String::from("Olá"));

    let second = Rc::clone(&first);

    println!("{}", Rc::strong_count(&first)); // 2
}
```

O `Rc` mantém um contador de quantas referências fortes existem para determinado valor.

Quando utilizamos `Rc::clone`, não estamos clonando os dados internos. Estamos criando outro ponteiro para o mesmo valor e incrementando o contador.

Quando o último `Rc` deixa de existir, ou seja, o contador chegar a 0, o valor é liberado automaticamente.

Podemos verificar o contador utilizando `Rc::strong_count`.

Veja que `Rc` permite múltiplos owners, mas não permite modificar diretamente o valor compartilhado, justamente para evitar *data races*. Ele fornece acesso compartilhado imutável, para conseguir modificar os valores precisamos usar o próximo tipo de _smart pointer_.

Além disso, `Rc` é destinado a programas de uma única thread. Na próxima semana vamos conhecer o `Arc`, que oferece contagem de referências para cenários concorrentes.

## `RefCell<T>` e Interior Mutability

É aqui que entra um padrão chamado *interior mutability*, implementado pelo `RefCell<T>`.

A ideia é permitir que um tipo seja modificado mesmo quando temos apenas uma referência imutável para ele.

Parece uma violação das regras de borrowing, não é? Pois veja:

```rust
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);

    *value.borrow_mut() += 5;

    println!("{}", value.borrow());
}
```

O `borrow()` fornece uma referência imutável, enquanto `borrow_mut()` fornece uma referência mutável.

A grande diferença é que, nesse caso, as regras de borrowing são verificadas em tempo de execução, e não durante a compilação.

Isso significa que ainda precisamos respeitar a regra de sempre ter várias referências imutáveis OU uma referência mutável, nunca as duas coisas ao mesmo tempo. A diferença é que agora o compilador não impede essas operações antecipadamente, ele as verifica enquanto seu programa roda, o próprio `RefCell` mantém um controle interno das referências ativas.

Se tentarmos violar essas regras, o programa entra em `panic`.

Por exemplo:

```rust
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);

    let first = value.borrow();

    let second = value.borrow_mut();

    println!("{first} {second}");
}
```

Esse código compila, mas provoca `panic` durante a execução: estamos tentando obter uma referência mutável enquanto existe uma referência imutável ativa. Precisamos nos livrar de uma das duas antes de acessar a outra.

Também existe `try_borrow()` e `try_borrow_mut()`, que permitem detectar um conflito sem provocar `panic`.

### `Rc<RefCell<T>>`

Agora podemos combinar os dois ponteiros para criar um frankenstein que resolve nosso problema:

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let first = Rc::new(RefCell::new(10));

    let second = Rc::clone(&first);

    *second.borrow_mut() += 5;

    println!("{}", first.borrow()); // 15
}
```

Temos dois owners do mesmo valor, e ambos conseguem observar as modificações.

Essa combinação é extremamente útil para estruturas de dados como grafos, árvores e outros modelos em que diferentes partes precisam compartilhar e modificar os mesmos elementos.

Entretanto, ela também torna mais fácil criar situações em que o borrowing só será verificado em tempo de execução, o que vai te fazer corrigir código quebrado de madrugada com seu chefe gritando com você. Utilize com cuidado.

## `Weak<T>`

Existe um último problema importante quando combinamos `Rc` e `RefCell`: ciclos de referências.

Imagine dois objetos que possuem referências fortes um para o outro: mesmo que todas as variáveis externas sejam destruídas, os contadores internos continuam sendo maiores que zero, o que faz com que eles nunca sejam destruídos.

Isso é chamado de *reference cycle* e pode provocar vazamentos de memória.

Para resolver esse problema, Rust oferece `Weak<T>`.

Uma referência fraca permite apontar para um valor gerenciado por `Rc` sem participar da contagem de ownership forte.

Podemos criar uma com `Rc::downgrade`:

```rust
use std::rc::{Rc, Weak};

fn main() {
    let value = Rc::new(42);

    let weak: Weak<i32> = Rc::downgrade(&value);

    println!("{}", Rc::strong_count(&value)); // 1

    drop(value);

    println!("{:?}", weak.upgrade()); // None
}
```

O `Weak` não mantém o valor vivo. Para tentar acessar o conteúdo, precisamos utilizar `upgrade()`, que devolve um `Option<Rc<T>>`, pois esse valor pode já ter sido liberado.

Se o valor ainda existir, receberemos `Some`, caso contrário recebemos `None`.

Uma aplicação bastante comum é representar uma relação entre pai e filho em uma árvore:

- O pai possui os filhos utilizando `Rc`.
- Cada filho possui uma referência fraca (`Weak`) para o pai.

Assim, os filhos não mantêm os pais vivos artificialmente e não criamos um ciclo de ownership forte.

É um detalhe importante para trabalhar com estruturas de dados mais complexas.

## Resumindo os smart pointers

Esses são os principais tipos que vimos:

| Tipo | Principal finalidade |
|---|---|
| `Box<T>` | Alocar um valor na heap, com ownership único. |
| `Rc<T>` | Compartilhar ownership imutável entre diferentes partes. |
| `RefCell<T>` | Permitir mutabilidade interna, verificando borrowing em runtime. |
| `Weak<T>` | Criar referências que não participam do ownership forte. |

Uma combinação bastante comum é `Rc<RefCell<T>>`, que permite compartilhar e modificar um mesmo valor em um programa single-threaded.

Sei que esse assunto dói um pouco a cabeça, mas tentem absorver cada um desses smart pointes com calma e um por vez. Passem para o próximo quando sentirem que estão confortáveis em usar o anterior.

# Juntando tudo

Imagine uma árvore que representa uma expressão matemática:

```rust
enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
}
```

Podemos representar uma expressão como:

```text
       *
      / \
     +   4
    / \
   2   3
```


Isso é chamado de **Abstract Syntax Tree**, que nesse caso representa `(2 + 3) * 4`.

Cada nó pode conter um número ou uma operação que possui outras duas expressões dentro dela.

Utilizamos `Box` para permitir a recursão e pattern matching para percorrer essa estrutura:

```rust
fn evaluate(expr: &Expr) -> i32 {
    match expr {
        Expr::Number(value) => *value,
        Expr::Add(left, right) => {
            evaluate(left) + evaluate(right)
        }
        Expr::Multiply(left, right) => {
            evaluate(left) * evaluate(right)
        }
    }
}
```

Veja como a combinação é natural: o pattern matching identifica o tipo de expressão e extrai seus operandos enquanto a recursão percorre a árvore até chegar aos valores.

## Exercícios de Fixação

Esses são para treinar sua mente e te colocar para pensar, não precisa entregar. Façam os que sentirem que vão te ajudar.

### 1. Destructuring

Considere:

```rust
struct User {
    name: String,
    age: u32,
    active: bool,
}

fn main() {
    let user = User {
        name: String::from("Nathan"),
        age: 20,
        active: true,
    };

    let User { name, age, .. } = user;

    println!("{name}: {age}");
}
```

a) O código compila?

b) O que aconteceu com o campo `active`?

c) A variável `user` continua utilizável depois do destructuring?

d) Modifique o código para realizar a operação utilizando uma referência, sem consumir os campos da struct.

### 2. Patterns refutáveis

Quais dos seguintes exemplos compilam? Explique o motivo.

a)

```rust
let (x, y) = (10, 20);
```

b)

```rust
let Some(x) = Some(10);
```

c)

```rust
let Some(x) = None;
```

d)

```rust
if let Some(x) = None {
    println!("{x}");
}
```

e)

```rust
let number = Some(42);

let Some(value) = number else {
    return;
};

println!("{value}");
```

### 3. Match Guards e `@`

Implemente uma função que classifique um número:

```rust
fn classify(number: i32) -> String
```

Ela deve produzir:

- `"negativo"` para números negativos;
- `"zero"` para zero;
- `"pequeno"` para números entre 1 e 10;
- `"médio"` para números entre 11 e 100;
- `"grande"` para os demais.

Utilize `match`, ranges e pelo menos um match guard ou operador `@`.

### 4. Box e recursão

Considere:

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
```

a) Por que precisamos de `Box` nessa definição?

b) O que aconteceria se substituíssemos `Box<List>` por `List`?

c) Construa uma lista contendo os valores `10`, `20` e `30`.

d) Implemente uma função recursiva que calcule a soma dos elementos utilizando pattern matching.

### 5. Entendendo `Rc`

Considere:

```rust
use std::rc::Rc;

fn main() {
    let first = Rc::new(String::from("Rust"));

    let second = Rc::clone(&first);
    let third = Rc::clone(&second);

    println!("{}", Rc::strong_count(&first));

    drop(second);

    println!("{}", Rc::strong_count(&first));
}
```

a) Quais valores serão impressos?

b) Por que `Rc::clone` não realiza uma cópia da `String`?

c) O que acontece com o valor quando o contador chega a zero?

d) Por que `Rc` não é adequado para compartilhar dados entre threads?

### 6. Interior Mutability

O que acontece quando executamos:

```rust
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);

    let first = value.borrow();

    let second = value.borrow_mut();

    println!("{first} {second}");
}
```

a) O código compila?

b) O que acontece durante a execução?

c) Como podemos modificar o código para que funcione?

d) Por que `RefCell` verifica essas regras em runtime?

### 7. `Weak`

Considere:

```rust
use std::rc::Rc;

fn main() {
    let value = Rc::new(42);
    let weak = Rc::downgrade(&value);

    drop(value);

    println!("{:?}", weak.upgrade());
}
```

a) Qual é o resultado?

b) Qual é a diferença entre `Rc` e `Weak`?

c) Por que `Weak` é útil para representar relações entre pai e filho em uma árvore?

## Aprofundamento

Caso queiram se aprofundar mais, leiam os capítulos 15 e 19 do livro *The Rust Programming Language*:

- Capítulo 15, smart pointers: https://doc.rust-lang.org/book/ch15-00-smart-pointers.html
- Capítulo 19, patterns e matching: https://doc.rust-lang.org/book/ch19-00-patterns.html

O capítulo 15 possui vários exemplos interessantes de estruturas recursivas e compartilhamento de ownership. Prestem bastante atenção em `Rc` e `RefCell`, principalmente na diferença entre verificações em compile time e runtime.

Já o capítulo 19 é uma referência bastante completa da sintaxe de patterns. Recomendo especialmente as seções sobre os lugares em que patterns podem ser utilizados e sobre padrões refutáveis e irrefutáveis.

# Projeto — Interpretador de expressões matemáticas

Uma parte da explicação deu um spoiler do projeto:

Crie um programa que representa e avalia expressões matemáticas utilizando uma árvore sintática.

A ideia é construir uma estrutura de dados que represente operações matemáticas aninhadas e consiga avaliá-las recursivamente.

Por exemplo, a expressão:

```text
(10 + 5) * (8 - 3)
```

pode ser representada pela árvore:

```text
          *
         / \
        +   -
       / \ / \
      10 5 8  3
```

O resultado esperado é:

```text
Resultado: 75
```

### Modelagem

Como eu sou bonzinho, aqui está um pouco do trabalho, comece com uma estrutura semelhante a esta:

```rust
enum Expr {
    Number(i64),
    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
}
```

Cada variante representa uma operação ou um número.

Os operadores binários possuem duas expressões internas, enquanto `Negate` possui apenas uma.

O `Box` permite que a estrutura seja recursiva sem que o compilador precise determinar um tamanho infinito.

### Requisitos

- Implemente a enum `Expr` com pelo menos as variantes apresentadas.
- Utilize `Box` para armazenar as expressões internas.
- Implemente uma função `evaluate(&Expr) -> Result<i64, EvalError>` que avalie recursivamente a árvore.
- Utilize pattern matching para identificar cada operação e acessar seus operandos.
- A função deve tratar divisão por zero sem provocar `panic`.
- Também devem ser tratados possíveis overflows nas operações aritméticas.
- Crie um `enum EvalError` para representar os erros de avaliação.
- Implemente uma função que converta uma expressão em uma representação textual, preservando os parênteses necessários para deixar clara a ordem das operações.
- Os `match` que percorrem `Expr` devem tratar explicitamente todas as variantes, sem utilizar `_` para esconder casos.
- Utilize referências sempre que não precisar consumir a árvore.
- Não utilize `clone()` apenas para contornar problemas de ownership.

Para tratar overflows, lembrem-se dos métodos `checked_add`, `checked_sub`, `checked_mul`, `checked_div` e `checked_neg` dos tipos inteiros. Eles retornam `Option`, em vez de provocar overflow e vão te ajudar a verificar quando isso ocorrer.

### Demonstração

Não é necessário implementar um parser de expressões matemáticas nesta atividade. O objetivo é construir a árvore diretamente no código e aprender a manipulá-la.

Uma implementação poderia ter hardocoded:

```rust
let expression = Expr::Multiply(
    Box::new(Expr::Add(
        Box::new(Expr::Number(10)),
        Box::new(Expr::Number(5)),
    )),
    Box::new(Expr::Subtract(
        Box::new(Expr::Number(8)),
        Box::new(Expr::Number(3)),
    )),
);
```

O programa deve conseguir representar a expressão, imprimi-la de maneira compreensível e calcular seu resultado.

### Desafios extras (opcionais)

- Implemente uma função que simplifique expressões. Por exemplo, `0 + x` pode ser substituído por `x`, assim como `x * 1`.
- Implemente uma função que conte quantas operações existem na árvore.
- Implemente uma função que encontre o maior e o menor número presente na expressão.
- Adicione uma operação de exponenciação.
- permita que diferentes expressões compartilhem uma mesma subexpressão utilizando `Rc`, em vez de duplicar a árvore.
- adicione um cache de avaliação utilizando `RefCell`, de maneira que o resultado de uma subexpressão possa ser armazenado e reutilizado.

Pense também em como utilizar `Weak` caso queira representar referências dos nós filhos para seus respectivos pais sem criar ciclos de ownership.

## Entrega

```text
semana6/
└── interpretador/
```

Dentro do seu diretório dessa semana.

O projeto deve poder ser executado normalmente utilizando `cargo run`.

Antes de escrever código, pode ajudar desenhar a árvore no papel: quais são os nós, quais operações possuem filhos e como a recursão percorre a estrutura (em geral, de baixo pra cima).

Pense também em qual é a diferença entre possuir uma expressão e possuir apenas uma referência para ela. Isso fará bastante diferença na implementação.

Não invente moda tentando buscar a solução mais curta ou mais sofisticada. Prefira código simples que você consiga explicar.
