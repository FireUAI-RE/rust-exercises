# Semana 4 - Tratamento de Erros, Traits e Lifetimes
Na semana passada, vimos como modelar dados com `structs` e `enums`. Porém, como vocês estão acostumados principalmente em C++, precisamos também de ter meios para criar relações entre esses tipos abstratos que construiímos para reutilizar código: todos os tópicos dessa semana tem relação com essa ideia.

O objetivo desta semana é aprender a tratar erros sem apelar para o `!panic`, entender como *generics* permitem escrever código que funciona com diferentes tipos, utilizar `traits` para definir comportamentos compartilhados (e como usar isso para delimitar os *generics* aceitos) e ter uma primeira noção de como `lifetimes` permitem ao compilador verificar a validade das referências.

Esses conceitos estão relacionados e se baseiam no que vimos nas semanas anteriores. `Result`, por exemplo, é um `enum` genérico,`Option` também é genérico e os `traits` são justamente o que permite especificar quais operações um tipo genérico precisa oferecer para que eles funcionem da mesma forma independentemente do tipo interno.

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
- Não é necessário utilizar iterators, closures, macros ou outras features mais avançadas, fica a seu critério.
- A organização do programa faz parte do exercício.
- Cada atividade indica os principais conceitos para que você possa revisar quando quiser.

## Introdução

Até agora, encontramos algumas situações em que um programa pode falhar:

- Um usuário pode digitar algo que não é um número
- Um arquivo pode não existir
- O usuário pode digitar algo que nem se parece com um dos comandos da sua CLI

Uma solução bastante comum em outras linguagens é utilizar tratamento de exceções como `try catch`. O problema é que elas podem aparecer em lugares inesperados e nem sempre fica claro, olhando para a assinatura de uma função, quais erros ela pode produzir. Além disso, fica sempre a dúvida se você trata esse erro ou joga ele pra cima e deixa o chamador resolver? Em geral o caminho de menor atrito faz com que exceções não sejam lidadas corretamente toda vez, e a solução acabe aparecendo em uma classe muito distante.

Rust escolhe um caminho diferente: os mecanismos para representar erros são explícitos e o compilador ajuda você a não esquecer que eles existem.

Além disso, vocês vão começar a perceber que muito código aparentemente diferente pode ser abstraído em uma única implementação. Uma função que encontra o maior elemento de uma lista de inteiros e outra que encontra o maior elemento de uma lista de caracteres, por exemplo, possuem praticamente a mesma lógica. Por que escrever duas vezes? Aliás, dependendo da familiaridade da biblioteca com macros, por que escrever? (aguardem cenas dos próximos capítulos)

É justamente esse tipo de problema que os genéricos resolvem.

# Tratamento de erros

## `panic!`

Existem situações em que o programa simplesmente não pode continuar, nesses casos, faz sentido realmente interromper ele imediatamente. Por exemplo, acessar um índice inválido de um vetor:

```
fn main() {
    let numbers = vec![1, 2, 3];

    println!("{}", numbers[99]);
}
```

O Rust não tem como inventar um valor válido para esse acesso. Nesse caso, o programa entra em `panic`.

Também podemos provocar isso diretamente:

```
fn main() {
    panic!("alguma coisa deu muito errado");
}
```

Por padrão, quando acontece um panic, o Rust imprime uma mensagem, apresenta informações sobre onde ocorreu a falha e encerra a execução.

Uma ferramenta bastante útil para investigar esses problemas é o backtrace. Basta executar:

```
RUST_BACKTRACE=1 cargo run
```

Isso mostra a sequência de chamadas que levou ao panic, o que é especialmente útil quando o erro acontece dentro de uma biblioteca que você está utilizando.

### Quando utilizar `panic!`?

O ponto importante é entender que `panic!` não é uma ferramenta matadora de todos os problemas para qualquer situação inesperada.

Por exemplo, imagine um programa que recebe a idade de um usuário: se ele digitar `abc`, temos um problema perfeitamente recuperável: basta informar que a entrada é inválida e pedir novamente, encerrar o programa inteiro por causa disso seria uma gambiarra preguiçosa.

Por outro lado, imagine que uma função interna depende de uma condição que deveria ser impossível de violar: se essa condição for quebrada, pode ser melhor interromper a execução do que continuar produzindo resultados incorretos, principalmente quando o programa é crítico.

Em geral:

- `panic!` para situações irrecuperáveis, bugs e invariantes(palavra chique pra premissas) que não deveriam ser violadas.
    
- `Result` para operações que podem falhar de maneira esperada e cujo erro pode ser tratado por quem chamou a função.
    

O detalhe importante é que devolver um erro permite que a função que chamou você decida o que fazer. Dar `panic` muda o fluxo de execução e tira essa escolha, é literalmente entrar em pânico.

## `Result`

Lembram de `Option`? Ele representa um valor que pode ou não existir.

`Result` segue uma ideia parecida, mas agora temos também uma informação sobre o que deu errado, não confundir e usar os dois de forma errada:

```
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

O `Ok` representa o sucesso e carrega o valor produzido pela operação. Já o `Err` representa uma falha e carrega alguma informação sobre o erro.

Repare que existem dois parâmetros genéricos que já já vamos ver:

- `T`: o tipo do resultado quando tudo funciona.
    
- `E`: o tipo do erro quando alguma coisa falha.
    

Vejam um exemplo bastante simples:

```
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("divisão por zero"));
    }

    Ok(a / b)
}

fn main() {
    match divide(10.0, 2.0) {
        Ok(result) => println!("Resultado: {result}"),
        Err(error) => println!("Erro: {error}"),
    }
}
```

A assinatura da função já deixa claro que ela pode falhar. Quem utiliza `divide` precisa decidir o que fazer com cada possibilidade e, como Rust é a melhor linguagem do mundo e tudo se inteliga, como Result é um `enum`, o compilador não vai te deixar compilar o programa enquanto você não tiver tratado todos os casos de erros possíveis, o que impede de você esquecer e ter que resolver esse B.O às duas da madrugada com seu chefe te xingando.

Pra isso, usamos um`match`, exatamente como fizemos com `Option`, para tratar todas as variantes.

Outra vantagem é que também podemos definir nossos próprios tipos de erro:

```
enum BankError {
    AccountNotFound,
    InvalidAmount,
    InsufficientFunds,
}
```

Assim, em vez de retornar uma `String` genérica, podemos representar precisamente os problemas que uma operação pode encontrar:

```
fn withdraw(balance: f64, amount: f64) -> Result<f64, BankError> {
    if amount <= 0.0 {
        return Err(BankError::InvalidAmount);
    }

    if amount > balance {
        return Err(BankError::InsufficientFunds);
    }

    Ok(balance - amount)
}
```

Isso é especialmente interessante quando começamos a escrever programas maiores. O tipo de retorno documenta quais falhas são possíveis e obriga o restante do programa a considerar essas possibilidades. De certa forma, você também está economizando trabalho de documentação do programa posterior

### `unwrap`, `expect` e `unwrap_or`

Assim como `Option`, `Result` possui alguns métodos bastante convenientes.

O `unwrap()` extrai o valor de `Ok`, mas provoca `panic` caso receba `Err`, em resumo, é o jeito preguiçoso de resolver o problema:

```
let number = "42".parse::<u32>().unwrap();
```

O `expect()` faz a mesma coisa, mas permite personalizar a mensagem do panic:

```
let number = "42"
    .parse::<u32>()
    .expect("o valor deveria ser um número");
```

Já `unwrap_or()` permite fornecer um valor padrão caso a operação falhe:

```
let number = "abc".parse::<u32>().unwrap_or(0);
```

Nesse caso, `number` recebe `0`.

Essas ferramentas são úteis em protótipos, testes e situações em que você realmente tem uma garantia externa de que o resultado será válido, também são muito válidos se o seu programa for pequeno e você não for rodar ele mais do que uma vez. Mas cuidado: utilizar `unwrap()` em uma entrada fornecida pelo usuário é praticamente pedir para seu programa quebrar, o apagão global da [Cloudflare de 18 de novembro de 2025](https://blog.cloudflare.com/18-november-2025-outage/?utm_source=chatgpt.com) foi causado por um desses, pense bem antes de usar.

Não adianta colocar um `Result` na assinatura da função e depois utilizar `unwrap()` em tudo. Você só está pegando um empréstimo de problema pra sua cabeça, e ele vai voltar com juros.

### `?`

Essa é uma das ferramentas mais bonitas do tratamento de erros em Rust: o operador `?`.

Imagine que temos a seguinte função:

```
use std::num::ParseIntError;

fn double(text: &str) -> Result<u32, ParseIntError> {
    let number = match text.parse::<u32>() {
        Ok(number) => number,
        Err(error) => return Err(error),
    };

    Ok(number * 2)
}
```

A função funciona, mas esse `match` é um tanto repetitivo. O que estamos fazendo é simplesmente devolver o erro caso a conversão falhe.

Podemos substituir tudo isso por:

```
use std::num::ParseIntError;

fn double(text: &str) -> Result<u32, ParseIntError> {
    let number = text.parse::<u32>()?;

    Ok(number * 2)
}
```

O operador `?` extrai o valor se o resultado for `Ok` e se for `Err`, retorna o erro imediatamente para quem chamou a função. É um padrão MUITO comum que vocês vão usar com frequência, e esse açucar sintático economiza muita digitação.

Repare que a função continua retornando `Result`. Isso é importante: o `?` não faz o erro desaparecer, ele apenas encaminha o problema para outro lugar. É muito útil quando essa é realmente a intenção

A única condição é que tipo de erro produzido pela operação precisa ser compatível com o tipo de erro que a função retorna. Quando os tipos são diferentes, o Rust pode tentar realizar conversões automaticamente através do trait `From`, assunto que vocês já vão começar a entender neste capítulo.

O `?` também pode ser utilizado com `Option`, desde que a função que o utiliza retorne `Option`.

# Generics

Agora que sabemos tratar erros, podemos começar a entender melhor uma coisa que já estava escondida nos exemplos anteriores: os tipos genéricos.

## Por que existem?
Vocês com certeza já sabem, mas o conceito é um pouco diferente de `templates`, paciência.
Imagine que queremos encontrar o maior elemento de uma lista:

```
fn largest(numbers: &[i32]) -> &i32 {
    let mut largest = &numbers[0];

    for number in numbers {
        if number > largest {
            largest = number;
        }
    }

    largest
}
```

E pra fazer a mesma coisa pra uma lista de `char`s:

```
fn largest_char(chars: &[char]) -> &char {
    let mut largest = &chars[0];

    for character in chars {
        if character > largest {
            largest = character;
        }
    }

    largest
}
```

Poderíamos copiar e colar esse código para cada tipo que quisermos suportar, mas isso seria bastante desagradável.

A solução é utilizar um parâmetro genérico, a sintaxe até parece um pouco com C, mas a diferença aparece cedo:

```
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut largest = items.first()?;

    for item in items {
        if item > largest {
            largest = item;
        }
    }

    Some(largest)
}
```

O `<T>` indica que a função trabalha com algum tipo genérico. Não precisamos saber exatamente qual é esse tipo para escrever sua implementação.

O `T` obviamente é apenas uma convenção, você pode escolher o nome que quiser. 

Repare agora na assinatura: `T: PartialOrd`. Isso significa que, diferente do C em que a princípio você pode substituir `T` pelo que você quiser, aqui não aceitamos qualquer tipo: apenas aqueles que implementam o _trait_`PartialOrd`, que logo veremos que pode ser traduzido para "somente aqueles que se comportam de uma determinada maneira"

Uma vantagem importante dessa abordagem é que Rust não precisa pagar um preço de desempenho por utilizar generics (um dos motivos porque o Linus Torvalds não aceitava PRs em C++, apenas C por MUUUUITOS anos no Kernel Linux), eles rodam rápido como código escrito à mão. O compilador realiza um processo chamado *monomorphization* onde durante a compilação ele gera implementações específicas para os tipos concretos utilizados, ou seja, escreve o código chato pra você.

## Structs genéricas

Assim como no C++, não são apenas funções que podem utilizar tipos genéricos: também podemos definir structs que funcionam com diferentes tipos.

```
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 1.0, y: 4.0 };
}
```

Nesse exemplo, os dois campos precisam possuir o mesmo tipo, pois ambos são definidos como `T`.

Caso queiramos tipos diferentes, basta declarar mais um parâmetro:

```
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let point = Point {
        x: 5,
        y: 4.0,
    };
}
```

Agora podemos misturar tipos diferentes.

Também podemos implementar métodos normalmente:

```
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
```

Repare que precisamos declarar o `T` novamente no `impl<T>`, isso informa ao compilador que estamos implementando métodos para qualquer instância de `Point<T>`. Podemos também ter um `impl` dedicado apenas para um tipo específico:

```
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}
```

Nesse caso, o método só existe para `Point<f64>`, uma instância de `Point<i32>` não terá acesso a ele.

## Enums genéricos

Lembram de `Option` e `Result`? Agora podemos entender como eles foram definidos:

```
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Isso significa que podemos utilizar `Option` e `Result` com praticamente qualquer tipo, sem precisar criar uma versão diferente de cada um.

É justamente essa combinação de `enum` e generics que torna essas abstrações tão úteis.

Vocês podem criar seus próprios enums genéricos da mesma maneira:

```
enum Message<T> {
    Text(T),
    Empty,
}

fn main() {
    let message = Message::Text(String::from("Olá"));
    let another = Message::Text(42);
}
```

Cada instância pode utilizar um tipo concreto diferente.

# Traits

Enfim chegamos a um dos conceitos mais importantes da linguagem.

Até agora, vimos que genéricos permitem escrever código que funciona com vários tipos. Mas existe um problema que não nos preocupamos muito no C++: nem toda operação faz sentido para qualquer tipo, e sempre tem um coleguinha bem burro para tentar usar esse tipo que não faz sentido com o seu `template`, depois cai no seu colo pra resolver porque quem implementou o `template` foi você.

Por exmemplo, lembram da função `largest`? Precisávamos comparar os elementos. Não faria sentido exigir que o compilador aceitasse qualquer tipo, pois nem todos possuem uma operação de comparação. Pra isso servem os `traits`, vejam como a linguagem inteira foi criada para nos impedir de fazer algo errado.

## Definindo comportamentos

Um trait é basicamente uma definição de comportamento compartilhado. Ele descreve quais métodos um tipo precisa implementar para oferecer determinada funcionalidade.É parecido com uma `interface` de outras linguagens como Java(se você teve essa amável experiência), embora existam diferenças importantes.

Vamos imaginar que temos diferentes tipos de conteúdo e queremos que todos possam produzir um resumo:

```
trait Summary {
    fn summarize(&self) -> String;
}
```

Aqui definimos um contrato: qualquer tipo que implementar `Summary` precisa oferecer um método `summarize` com essa assinatura. A ideia é: Eu não ligo para a implementação específica que você resolver, só preciso que tenha esse nome, receba e retorne a mesma coisa para eu conferir os tipos, se não funcionar como você queria com o meu código, você que implementou errado.

Podemos implementar esse comportamento em diferentes structs:

```
struct NewsArticle {
    headline: String,
    author: String,
}

struct SocialPost {
    username: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{} por {}", self.headline, self.author)
    }
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}
```

Agora os dois tipos possuem o mesmo comportamento, mas cada um implementa esse comportamento da sua própria maneira.

Repare na sintaxe:

```
impl Summary for NewsArticle
```

Diferente do `impl` que utilizamos anteriormente para definir métodos próprios de uma `struct`, agora estamos implementando um `trait` para um tipo.

Uma struct pode implementar vários `traits` diferentes, assim como um mesmo `trait` pode ser implementado por vários tipos.

### Utilizando traits em funções genéricas

Lembra do `PartialOrd` que encontramos na função `largest`?, é só um `trait` que já foi definido pelo Rust, você não precisa refazer ele!

Ele é um trait da biblioteca padrão que define um comportamento de comparação parcial(maior, menor ou igual). Quando escrevemos `T: PartialOrd`, estamos dizendo que só aceitamos tipos que oferecem esse comportamento.

Podemos fazer a mesma coisa com nossos próprios traits:

```
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}
```

Agora essa função aceita qualquer tipo que implemente `Summary`.

Também existe uma sintaxe mais curta para esse caso:

```
fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}
```

As duas formas são bastante parecidas e idênticas em funcionamento. Por enquanto, pense nelas como duas maneiras de dizer que um parâmetro precisa implementar determinado trait.

Isso é extremamente poderoso: conseguimos escrever funções e `struct`s que não são nem específica demais nem aceitam todo mundo, é um subconjunto de todos os tipos cuidadosamente escolhido!

### Traits e `derive`

Vocês já encontraram isso na semana passada:

```
#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}
```

Agora sabemos o que está acontecendo.

`Debug`, `Clone` e `PartialEq` são traits. O `derive` é um macro que pede ao compilador para gerar implementações desses comportamentos automaticamente, quando isso é possível. O código se escreve sozinho! É o que temos mais próximo de magia negra no Rust.

Também podemos definir nossos próprios traits, mas não existe um `derive` automático para qualquer comportamento arbitrário que inventarmos, a não ser que você mesmo construa um `macro` para isso (assunto pro futuro).

# Lifetimes

Por último, vamos falar de um assunto que costuma causar bastante confusão: lifetimes.

Vocês já conhecem ownership e borrowing, por isso, sabemos que uma referência não pode continuar sendo utilizada depois que o valor ao qual ela aponta deixa de existir.

O compilador verifica isso automaticamente na maioria das situações, mas tem situações em que isso é um problema **indecidível**, não tem como o compilador saber sem uma ajudinha.

## O problema das referências

Imagine uma função que recebe duas strings e devolve uma delas:

```
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

O código parece perfeitamente razoável, porém, ele não compila.

O problema é que o compilador não sabe qual das duas referências será devolvida. Se ambas possuírem lifetimes diferentes, qual delas determina a validade da referência retornada? Ou seja, quando o compilador está liberado para limpar a memória?

Precisamos explicitar essa relação:

```
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

A sintaxe pode parecer estranha, mas a ideia é simples.

O `'a` é um parâmetro de lifetime, funciona como uma variável mesmo. Estamos informando que as duas referências recebidas e a referência retornada estão relacionadas ao mesmo lifetime, algo no sentido de:

"Seja a o lifetime de x, o lifetime de y também é a"

Você pode escolher nomes maiores, costuma ficar feio e não compensar tanto.

Isso não significa que estamos aumentando a duração de nenhuma referência! A função não consegue manter uma referência viva artificialmente, só estamos dando uma colinha para o compilador.

Outra maneira de visualizar isso é imaginar que o lifetime `'a` representa o menor período durante o qual ambas as referências podem ser utilizadas.

O compilador verifica se essa relação é válida e impede que o resultado seja utilizado depois que a referência original deixar de ser válida.

## Lifetimes implícitos

A boa notícia é que, na maior parte do tempo, não precisamos escrever lifetimes manualmente, pelo contrário, existe trabalho intenso para diminuir ao máximo essas situações, pode ser que essa feature suma ou se torne quase inaplicável a medida que Rust evolui.

Por exemplo, uma função que recebe uma referência e devolve outra:
```
fn first_word(text: &str) -> &str {
    // implementação
}
```

Não precisa declarar `'a` porque o compilador já consegue inferir a relação entre a entrada e a saída.

Existem regras de *lifetime elision* que permitem omitir essas anotações em situações comuns.

Portanto, não precisa sair adicionando `'a` em toda referência que encontrarem, só escrevam código Rust normal e adicione quando o compilador reclamar contigo.

## Structs com referências

Também podemos definir structs que armazenam referências:

```
struct Excerpt<'a> {
    text: &'a str,
}
```

Agora a própria struct possui um parâmetro de lifetime.

Isso significa que uma instância de `Excerpt` não pode continuar existindo depois que a referência armazenada nela deixa de ser válida. Eu sei, dá um nó na cabeça.

Não precisamos nos aprofundar em todas as regras agora. O importante é entender o problema que elas resolvem e conseguir ler essa sintaxe quando ela aparecer.

# Juntando tudo

Esses conceitos são tão utéis em isolamento quanto quando utilizados em conjunto.

Imagine uma função que recebe uma coleção de elementos, procura algum deles e pode falhar. Podemos ter uma struct genérica, um trait que define o comportamento dos elementos e um `Result` para representar possíveis erros.

```
trait HasID {
    fn id(&self) -> u32;
}

struct Repository<T> {
    items: Vec<T>,
}

impl<T: HasID> Repository<T> {
    fn find(&self, id: u32) -> Option<&T> {
        self.items.iter().find(|item| item.id() == id)
    }
}
```

O `Repository` não precisa saber se armazena usuários, livros ou produtos. Ele só precisa saber que o tipo implementa `HasID`. Ficou claro o tanto que essas ferramentas são poderosas?

É esse tipo de abstração que permite escrever código reutilizável sem abrir mão da segurança do sistema de tipos.

## Exercícios de Fixação

Esses são para treinar sua mente e te colocar para pensar, não precisa entregar. Façam os que sentirem que vão te ajudar.

### 1\. `panic` ou `Result`?

Para cada situação, diga se faz mais sentido utilizar `panic!` ou retornar um `Result`. Explique sua escolha (pode ser mentalmente).

a) Um usuário tentou abrir um arquivo que não existe.

b) Uma função interna recebeu um estado que deveria ser impossível de produzir.

c) O usuário digitou uma string no lugar de um número.

d) Um programa encontrou um índice inválido em uma estrutura interna por causa de um bug.

e) Uma transferência bancária foi solicitada com saldo insuficiente.

### 2\. Corrija o tratamento de erros

O código abaixo funciona, mas tem um problema:

```
fn parse_age(text: &str) -> u32 {
    text.parse::<u32>().unwrap()
}

fn main() {
    let age = parse_age("abc");

    println!("{age}");
}
```

Modifique a função para que ela siga as boas práticas que você acabou de aprender, isso vai envolver modificar tanto `parse_age` quanto a `main`.

### 3\. Utilize `?`
Reescreva a função abaixo utilizando o operador `?`:

```
use std::num::ParseIntError;

fn increment(text: &str) -> Result<u32, ParseIntError> {
    let number = match text.parse::<u32>() {
        Ok(number) => number,
        Err(error) => return Err(error),
    };

    Ok(number + 1)
}
```

### 4\. Generalize
Temos duas funções praticamente iguais:

```
fn largest_i32(items: &[i32]) -> Option<&i32> {
    let mut largest = items.first()?;

    for item in items {
        if item > largest {
            largest = item;
        }
    }

    Some(largest)
}

fn largest_char(items: &[char]) -> Option<&char> {
    let mut largest = items.first()?;

    for item in items {
        if item > largest {
            largest = item;
        }
    }

    Some(largest)
}
```

Transforme as duas em uma única função genérica. Pesquise qual trait precisa ser implementado pelo tipo para que a comparação funcione.

### 5\. Implemente um trait

Crie duas structs diferentes, por exemplo `Book` e `Movie`.

Defina um trait `Describable` com um método `describe`, que devolve uma `String`.

Implemente esse trait nas duas structs e escreva uma função genérica que receba qualquer tipo que implemente `Describable`.

### 6\. Entenda os lifetimes

Considere a função:

```
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

a) O que significa `'a`?

b) Por que as duas referências de entrada precisam compartilhar esse lifetime?

c) Essa função garante que a referência retornada será a que possui o maior tempo de vida?

d) O que acontece se uma das strings deixar de existir antes de utilizarmos o resultado?

### 7\. Compila? Explique.

a)

```
fn largest<T>(items: &[T]) -> Option<&T> {
    let mut largest = items.first()?;

    for item in items {
        if item > largest {
            largest = item;
        }
    }

    Some(largest)
}
```

b)

```
trait Printable {
    fn print(&self);
}

struct User {
    name: String,
}

fn display<T: Printable>(item: &T) {
    item.print();
}

fn main() {
    let user = User {
        name: String::from("Nathan"),
    };

    display(&user);
}
```

c)

```
fn main() {
    let reference;

    {
        let value = String::from("hello");
        reference = &value;
    }

    println!("{reference}");
}
```

Se não compilar, explique o motivo e corrija o código mudando o mínimo possível.

## Aprofundamento

Caso queira se aprofundar mais, leia os capítulos 9 e 10 do livro *The Rust Programming Language*:

- Capítulo 9, tratamento de erros: https://doc.rust-lang.org/book/ch09-00-error-handling.html
    
- Capítulo 10, genéricos, traits e lifetimes: https://doc.rust-lang.org/book/ch10-00-generics.html
    
O capítulo 9 é especialmente importante para entender quando utilizar `panic!` e quando devolver um `Result`.

O capítulo 10 possui bastante conteúdo novo. Não tentem decorar toda a sintaxe de uma vez. Digitem os exemplos, experimentem alterar os tipos e observem as mensagens do compilador.

## Projeto — Analisador de logs

Crie um programa que analisa arquivos de logs de um servidor. Cada linha representa um evento e segue o formato:

```text
2026-12-11T20:30:00;INFO;servidor iniciado
2026-12-11T20:31:15;WARN;uso de memória elevado
2026-12-11T20:32:01;ERROR;falha ao conectar ao banco
2026-12-11T20:33:42;INFO;conexão restabelecida
2026-12-11T20:34:10;TRACE;requisição recebida
```

Os campos são separados por `;` e representam, respectivamente, o horário, o nível de severidade e a mensagem.

O programa deve ler um arquivo fornecido como argumento, analisar suas linhas e produzir um relatório com os eventos válidos e algumas estatísticas.

Uma saída possível:

```text
Eventos encontrados:

[20:30:00] INFO: servidor iniciado
[20:31:15] WARN: uso de memória elevado
[20:32:01] ERROR: falha ao conectar ao banco
[20:33:42] INFO: conexão restabelecida

Linhas inválidas: 1

Resumo:
INFO: 2
WARN: 1
ERROR: 1
```

### Requisitos

- Crie uma `struct LogEntry` que represente um evento, contendo horário, nível de severidade e mensagem.
- Crie um `enum LogLevel` com pelo menos as variantes `Info`, `Warning` e `Error`.
- Crie um `enum ParseError` para representar os possíveis erros durante a análise de uma linha. Considere pelo menos formato inválido, horário vazio, nível desconhecido e mensagem vazia, mas não pare por ai!
- Implemente uma função `parse_line` que receba uma linha e devolva `Result<LogEntry, ParseError>`.
- Linhas inválidas devem ser ignoradas, mas precisam ser contabilizadas e apresentar o número da linha e o motivo do erro.
- O programa deve continuar analisando o restante do arquivo mesmo quando encontrar uma linha inválida.
- Caso o arquivo não possa ser aberto ou lido, o programa deve informar o problema sem provocar `panic`.
- Utilize `?` para propagar erros de operações que possam falhar.
- O relatório deve apresentar a quantidade de eventos de cada nível de severidade.
- Não utilize `unwrap()` ou `expect()` para processar os dados.
- Implemente `Display` para `ParseError`, produzindo mensagens de erro mais amigáveis.

### Lifetimes

Aqui vem a parte mais interessante do exercício.

O `LogEntry` deve armazenar referências para o horário e para a mensagem, em vez de criar novas `String`s para esses campos.

Ou seja, algo próximo de:

```rust
struct LogEntry<'a> {
    timestamp: &'a str,
    level: LogLevel,
    message: &'a str,
}
```

A função `parse_line` deve devolver uma estrutura que empresta esses dados da linha recebida, como eu sou bonzinho, fica a assinatura de dica:

```rust
fn parse_line<'a>(line: &'a str) -> Result<LogEntry<'a>, ParseError>
```

A ideia é que vocês consigam armazenar várias dessas estruturas em um `Vec`, todas referenciando partes do conteúdo original do arquivo.

Isso exige um pouco de atenção com lifetimes: o conteúdo original precisa continuar válido enquanto as referências forem utilizadas.

**Não utilize `clone()` ou `to_string()` para contornar esse problema.** O objetivo é justamente entender como trabalhar com referências que possuem tempos de vida relacionados.

### Desafios extras (opcionais)

- Implemente `std::error::Error` para seu tipo de erro.
- Adicione um filtro para que o usuário possa visualizar apenas eventos de determinado nível.
- Mostre qual foi o último erro registrado e em qual linha ele aconteceu.
- Calcule quantos segundos se passaram entre o primeiro e o último evento, considerando que os horários são do mesmo dia.

A interface é livre. O programa deve receber o caminho do arquivo pelo terminal, por exemplo:

```bash
cargo run -- logs.txt
```
