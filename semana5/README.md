# Coleções da Biblioteca Padrão e Introdução à Programação Funcional

Na semana passada, vimos como utilizar generics, traits e lifetimes para criar abstrações reutilizáveis e seguras. Agora vamos começar a utilizar algumas das estruturas e ferramentas mais importantes da biblioteca padrão do Rust.

O objetivo desta semana é entender como trabalhar com coleções de dados, conhecer melhor `Vec`, `String` e `HashMap`, aprender a utilizar closures e iterators e começar a reconhecer o estilo de programação funcional (único jeito certo de programar) que aparece bastante no que chamamos de Rust idiomático.

Esses conceitos estão bastante relacionados. `Vec` e `HashMap`, por exemplo, são tipos genéricos que armazenam outros tipos, iterators são uma forma de percorrer essas coleções sem precisar implementar manualmente toda a lógica de iteração e closures permitem definir o comportamento que será aplicado em cada elemento.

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
- Nesta semana, procure utilizar closures e iterators em vez de implementar todas as operações manualmente com `for`.
- Não é necessário utilizar macros ou outras features mais avançadas, fica a seu critério.
- A organização do programa faz parte do exercício.
- Cada atividade indica os principais conceitos para que você possa revisar quando quiser.

## Introdução

Até agora, trabalhamos bastante com tipos que representam um único valor, começando com os primitivos como`i32`, `String`, etc e eventulamente nossos próprios Tipos Abstratos de Dados, utilizando `structs` e `enums`.

Mas e quando precisamos armazenar uma quantidade variável de elementos? Ou relacionar uma chave a determinado valor? Ou simplesmente construir uma lista de palavras e contar quantas vezes cada uma aparece? Para isso usam-se as coleções já implementadas na biblioteca padrão do Rust. Caso não seja gatilho, podemos também chamá-las de Estruturas de Dados.

Além disso, existe uma diferença interessante entre escrever um programa que percorre uma lista e faz alguma coisa com cada elemento manualmente e escrever um programa que descreve o que queremos fazer com esses elementos. A primeira forma é imperativa, a segunda é funcional.

Por exemplo, imagine que queremos pegar todos os números pares de uma lista, multiplicá-los por dois e calcular a soma.

Podemos escrever vários `for` e `if`, controlar índices e criar variáveis auxiliares. O problema é que isso é lento, verboso e não representa bem uma lógica que na nossa cabeça é tão simples. Por sorte, a melhor linguagem de programação do mundo oferece ferramentas para expressar essa transformação diretamente, o que veremos que são recursos de programação funcional.

# Coleções

Diferentemente dos arrays e tuples, as coleções da biblioteca padrão armazenam seus dados no heap, ou seja, seu tamanho é variável. Por isso, a quantidade de elementos pode crescer ou diminuir durante a execução.

Vamos estudar três das mais utilizadas:

- `Vec<T>`: uma sequência de elementos do mesmo tipo.
- `String`: uma sequência de bytes que representa texto em UTF-8.
- `HashMap<K, V>`: uma estrutura que associa chaves a valores.

## `Vec`

O `Vec<T>`, também chamado de vector, é provavelmente a coleção que vocês mais vão utilizar.

Ele permite armazenar uma quantidade variável de elementos, todos do mesmo tipo, de maneira semelhante ao `std::vector` do C++.

Podemos criar um vetor vazio ou já inicializado:

```rust
fn main() {
    let numbers: Vec<i32> = Vec::new();

    let other_numbers = vec![1, 2, 3, 4, 5];
}
```

O `vec!` é um macro que facilita bastante a criação de vetores. O compilador consegue inferir o tipo dos elementos a partir dos valores fornecidos.

Para adicionar elementos, utilizamos `push`:

```rust
fn main() {
    let mut numbers = Vec::new();

    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
}
```

Assim como qualquer outra variável, precisamos utilizar `mut` para permitir modificações no vetor.

Também podemos remover o último elemento com `pop`. Repare que, por não existir a garantia de que o vetor possui algum elemento, essa função devolve um `Option` (exatamente como aprendemos!):

```rust
let mut numbers = vec![1, 2, 3];

let last = numbers.pop();

println!("{:?}", last); // Some(3)
```

### Acessando elementos

Existem duas maneiras principais de acessar um elemento de um vetor.

A primeira é utilizando índices, assim como no C:

```rust
let numbers = vec![10, 20, 30];

let first = &numbers[0];
```

Entretanto, diferentemente do C que te permite dá a diversão de permitir um buffer overflow, ao tentar acessar um índice que não existe o Rust puxa sua orelha e provoca um `panic`.

A segunda maneira, um pouco menos dramática, é utilizar `.get()`, que devolve um `Option`:

```rust
let numbers = vec![10, 20, 30];

match numbers.get(10) {
    Some(number) => println!("{number}"),
    None => println!("Índice inválido"),
}
```

Essa segunda abordagem é especialmente útil quando o índice vem de alguma entrada do usuário: não queremos derrubar nosso programa porque alguém digitou um número absurdo.

Veja como os conceitos que já estudamos vão se tornando úteis naturalmente.

### Ownership e borrowing

Como um `Vec` possui seus elementos, também precisamos respeitar as regras de ownership que já conhecemos.

Por exemplo:

```rust
let numbers = vec![1, 2, 3];

for number in &numbers {
    println!("{number}");
}
```

O `&` faz com que a iteração utilize referências imutáveis. O vetor continua existindo depois do loop.

Também podemos modificar os elementos:

```rust
let mut numbers = vec![1, 2, 3];

for number in &mut numbers {
    *number *= 2;
}
```

Agora temos referências mutáveis para os elementos e podemos alterar seus valores.

Por último, podemos consumir o vetor:

```rust
let numbers = vec![1, 2, 3];

for number in numbers {
    println!("{number}");
}
```


Nesse caso, os elementos são movidos para dentro da iteração. O vetor deixa de estar disponível depois do fim do `for`.

Uma (quase) gambiarra interessante: se precisarmos armazenar elementos de tipos diferentes em um vetor, podemos utilizar um `enum` que represente todas as possibilidades:

```rust
enum Cell {
    Integer(i32),
    Float(f64),
    Text(String),
}

let row = vec![
    Cell::Integer(42),
    Cell::Float(3.14),
    Cell::Text(String::from("hello")),
];
```

O vetor continua armazenando um único tipo: `Cell`. O que muda é que cada elemento pode representar uma variante diferente.

## `String`

Vocês já utilizaram bastante `String`, mas agora precisamos entender um detalhe importante sobre sua implementação.

Em Rust, `String` é uma sequência de bytes codificada em UTF-8, que possui ownership sobre esses dados e pode crescer ou diminuir durante a execução.

Já `&str` é uma referência para uma sequência de texto UTF-8 armazenada em outro lugar, por isso, ela não tem ownership e não pode diminuir ou crescer durante a execução.

Podemos criar strings de algumas maneiras:

```rust
let empty = String::new();

let hello = String::from("Olá");

let world = "mundo".to_string();
```

Para modificar uma string, temos alguns métodos bastante convenientes:

```rust
let mut message = String::from("Olá");

message.push('!');

message.push_str(" Como vai?");

println!("{message}");
```

`push` recebe um `char`, enquanto `push_str` recebe uma referência de string (`&str`).

Também podemos concatenar strings utilizando `format!`:

```rust
let first = String::from("Rust");
let second = String::from("é");

let sentence = format!("{second} incrível com {first}!");
```

Funciona de forma idêntica ao que vocês já estão acostumados com `println!`.

Diferentemente de algumas operações com `+`, `format!` não consome as strings utilizadas para construir o resultado, porque ele é um macro, então ele só reescreve o código (veremos isso depois).

### Por que não podemos utilizar índices?

Aqui começa uma das partes mais interessantes do capítulo.

Em C e C++, estamos acostumados a acessar caracteres de uma string utilizando índices. No Rust, isso não é permitido:

```rust
let hello = String::from("Olá");

let first = hello[0]; // Não compila!
```

Mas por quê?

Lembram que `String` é uma sequência de bytes UTF-8? Um caractere nem sempre ocupa o mesmo tamanho (lembre-se da aula de representação, ele é capaz de crescer para representar símbolos que precisam de mais bits).

Por exemplo, a letra `a` ocupa um byte, mas `ç` ocupa dois. Outros caracteres podem ocupar ainda mais.

Isso significa que acessar o byte de índice zero não necessariamente corresponde a acessar o primeiro caractere, e acessar um índice arbitrário pode até produzir um corte inválido no meio de um caractere UTF-8.

Rust prefere não permitir essa operação e deixar você escolher explicitamente o que deseja acessar.

Se queremos percorrer os caracteres:

```rust
let hello = String::from("Olá!");

for character in hello.chars() {
    println!("{character}");
}
```

Se queremos os bytes:

```rust
for byte in hello.bytes() {
    println!("{byte}");
}
```

Existe uma diferença entre bytes, valores escalares Unicode (`char`) e aquilo que nós, seres humanos, consideramos letras. Um caractere visual pode até ser composto por mais de um valor Unicode.

Por isso, não confundam `chars()` com uma função que necessariamente conta letras visíveis na tela. Em geral, provavelmente vocês não vão encontrar um caso tão específico com muita frequência.

Outro detalhe interessante:

```rust
let hello = String::from("Hola");
let russian = String::from("Здравствуйте");

println!("{}", hello.len());   // 4
println!("{}", russian.len()); // 24
```

`len()` devolve a quantidade de bytes, não a quantidade de caracteres.

Se quisermos contar valores `char`, podemos utilizar:

```rust
let count = russian.chars().count();
```

Essa é uma escolha deliberada da linguagem: trabalhar corretamente com UTF-8 é mais importante do que fingir que toda string é um array de caracteres de um byte, principalmente para aplicações de baixo nível.

## `HashMap`

Chegamos à terceira coleção.

Um `HashMap<K, V>` armazena associações entre chaves e valores. É semelhante ao `std::unordered_map` do C++ e aos dicionários de outras linguagens.

Por exemplo, imagine que queremos armazenar a pontuação de vários times:

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    println!("{:?}", scores);
}
```

Precisamos importar `HashMap` porque ele não faz parte do prelude da biblioteca padrão.

Assim como os vetores, todas as chaves precisam ter o mesmo tipo e todos os valores precisam ter o mesmo tipo.

Também existe uma exigência interessante: os tipos utilizados como chaves precisam implementar `Eq` e `Hash`. Não se preocupem muito com isso agora, são traits da biblioteca padrão que permitem ao `HashMap` comparar e calcular o hash das chaves, que é o que permite acesso em O(1) - (assunto discutido intensamente na disciplina de Estrutura de Dados).

### Consultando valores

Para consultar um valor, utilizamos `get`:

```rust
let score = scores.get("Blue");
```

O retorno é um `Option<&V>`, pois a chave pode não existir.

Isso significa que podemos utilizar exatamente o que aprendemos:

```rust
match scores.get("Blue") {
    Some(score) => println!("Pontuação: {score}"),
    None => println!("Time inexistente"),
}
```

### Ownership

Um detalhe importante é que o `HashMap` assume ownership das chaves e valores inseridos, quando eles não são `Copy`.

```rust
let key = String::from("Blue");
let value = 10;

scores.insert(key, value);

// key não pode mais ser utilizada aqui.
```

O `String` foi movido para dentro da coleção, enquanto o `i32` foi copiado.

### `entry`

Agora vamos ver uma das operações mais úteis do `HashMap`.

Imagine que queremos contar quantas vezes cada palavra aparece em um texto.

Uma implementação ingênua precisaria verificar se a palavra existe, criar uma entrada caso não exista e incrementar o contador caso já exista.

O `HashMap` oferece uma API chamada `entry`, que simplifica bastante essa operação:

```rust
use std::collections::HashMap;

fn main() {
    let text = "hello world wonderful world";

    let mut frequencies = HashMap::new();

    for word in text.split_whitespace() {
        let count = frequencies.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", frequencies);
}
```

O `entry` representa uma entrada que pode ou não existir. Já `or_insert` devolve uma referência mutável para o valor existente ou insere um valor padrão caso a chave ainda não esteja presente. Basicamente ele encapsula a lógica de um if para checar se a referência existe.

É por isso que precisamos do `*` para incrementar o contador: estamos modificando o valor através de uma referência mutável.

Esse padrão é tão comum que vocês provavelmente vão encontrá-lo em praticamente todo projeto que utilize `HashMap`. Já acostume com o `*`

Uma última observação: diferente de um vetor, um `HashMap` não garante a ordem dos elementos durante a iteração. Não assumam que os elementos serão impressos na ordem em que foram inseridos, a operação interna pode mover cada linha a vontade.

# Programação funcional

Agora que conhecemos as coleções, podemos começar a explorar um estilo diferente de trabalhar com elas, também conhecido como o jeito certo de programar.

Rust possui algumas ferramentas inspiradas em programação funcional, existe uma gama de linguagens focadas só nisso, como Haskell ou Clojure. Não vamos entrar em debates filosóficos sobre o que realmente significa ser uma linguagem funcional, eles duram bastante tempo, mas vamos estudar duas estruturas bastante importantes nesse paradigma: closures e iterators.

## Closures

Closures são funções anônimas (literalmente sem nome) que podem ser armazenadas em variáveis ou passadas como argumentos para outras funções.

Em geral, elas são bastante parecidas com funções normais, mas elas também servem como variáveis:

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let add_one = |x: i32| x + 1;

    println!("{}", add_one(10));
}
```

A sintaxe utiliza `||` para delimitar os parâmetros e permite omitir algumas informações que o compilador consegue inferir. Eu gosto de ler `|x| x * 2` como "para todo x, faça x * 2".

Podemos também utilizar blocos maiores:

```rust
let calculate = |number: i32| {
    let doubled = number * 2;
    doubled + 1
};
```

O último elemento de uma closure também pode ser sua expressão de retorno, assim como acontece com funções normais.

### Capturando o ambiente

Aqui está uma diferença importante entre funções e closures: closures conseguem acessar variáveis fora do escopo onde foram definidas.

```rust
fn main() {
    let threshold = 10;

    let is_large = |number: i32| number > threshold;

    println!("{}", is_large(15)); // true
}
```

A closure consegue utilizar `threshold` sem precisar receber essa variável como parâmetro, isso é chamado de captura do ambiente.

E aqui o sistema de ownership aparece novamente. Existem três formas principais de capturar valores:

- Por referência mutável: a closure modifica o valor capturado.
- Por referência imutável: a closure apenas lê o valor.
- Por ownership: a closure assume a propriedade do valor.

Comecemos com a referência mutavel:

```rust
fn main() {
    let mut counter = 0;

    let mut increment = || {
        counter += 1;
    };

    increment();
    increment();

    println!("{counter}");
}
```

Como estamos modificando `counter`, a closure precisa de uma referência mutável e a própria variável que armazena a closure precisa ser `mut`.

Também podemos forçar uma captura por valor utilizando `move`:

```rust
fn main() {
    let name = String::from("Nathan");

    let greet = move || {
        println!("Olá, {name}");
    };

    greet();

    // name não pode mais ser utilizada aqui.
}
```

O `move` faz com que a closure capture os valores por ownership o que torna eles inválidos após o retorno dela, exceto para tipos que implementam `Copy` onde (duh) é feita uma cópia.

### `Fn`, `FnMut` e `FnOnce`

Lembram dos traits? Pois é, se closures são funções como valores, eles também precisam de tipos, e implementamos esses tipos usando Traits também!

Existem três traits que representam diferentes capacidades de uma closure:

- `Fn`: não consome nem modifica os valores capturados. Pode ser chamada várias vezes.
- `FnMut`: pode modificar os valores capturados, mas não os consome. Também pode ser chamada várias vezes.
- `FnOnce`: pode consumir valores capturados. É garantido apenas que poderá ser chamada uma vez.

Todas as closures implementam `FnOnce` e dependendo de como utilizam o ambiente, também podem implementar `FnMut` e `Fn`, que são subconjuntos do conjunto maior.

Não precisam decorar todos os detalhes agora, o importante é entender que essas diferenças existem e que elas são utilizadas pelo compilador para checar os tipos da mesma forma como é feita no restante da linguagem. 

Isso vai ficar mais claro a seguir, pois vamos estudar vários métodos que recebem closures como parâmetros.

## Iterators
Essa é uma das ferramentas mais importantes do Rust moderno e simplifica muito a lógica de algumas funções.

Um iterator é uma abstração que permite percorrer uma sequência de elementos sem precisar controlar manualmente cada posição.

Até agora, quando queríamos percorrer um vetor, utilizávamos:

```rust
let numbers = vec![1, 2, 3, 4, 5];

for number in &numbers {
    println!("{number}");
}
```

O que talvez vocês não saibam é que o próprio `for` utiliza iterators internamente.

Podemos criar um explicitamente:

```rust
let numbers = vec![1, 2, 3];

let numbers_iter = numbers.iter();

for number in numbers_iter {
    println!("{number}");
}
```

O iterator é responsável por determinar qual é o próximo elemento e quando a sequência terminou.

Formalmente, iteradores são implementados como um `trait` genérico que implementa uma função `next`, reponsável por a cada momento devolver o elemento da coleção. Assim, percorrer um iterador nada mais é do que aplicar a função `next` sucessivamente.

### `iter`, `iter_mut` e `into_iter`

Existem três maneiras bastante comuns de criar iterators a partir de coleções:

```rust
let numbers = vec![1, 2, 3];

// Referências imutáveis
for number in numbers.iter() {
    println!("{number}");
}

// Referências mutáveis
for number in numbers.iter_mut() {
    *number *= 2;
}

// Consome o vetor
for number in numbers.into_iter() {
    println!("{number}");
}
```

A diferença é o que acontece com os elementos:

- `iter()` devolve referências imutáveis.
- `iter_mut()` devolve referências mutáveis.
- `into_iter()` consome a coleção e devolve seus elementos por valor.

É exatamente a mesma ideia de ownership e borrowing que já conhecemos.

### Iterators são preguiçosos (lazy)

Esse detalhe é muito importante por questões de performance.

Diferentemente de um `for`, criar um iterator ou aplicar uma transformação sobre ele não necessariamente executa alguma coisa imediatamente.

Nesse caso:

```rust
let numbers = vec![1, 2, 3];

let doubled = numbers.iter().map(|n| n * 2);
```

Nesse momento, nada foi percorrido (já chegamos no que o `map` faz). Apenas construímos um novo iterator que sabe como multiplicar cada elemento por dois e só vamos de fato executar essa operação quando o valor resultante for utilizado em algum lugar.

Isso é chamado de *lazy evaluation*.

Para realmente executar a operação, precisamos consumir o iterator.

Uma das maneiras mais comuns é utilizar `collect`:

```rust
let numbers = vec![1, 2, 3];

let doubled: Vec<i32> = numbers
    .iter()
    .map(|n| n * 2)
    .collect();

println!("{:?}", doubled); // [2, 4, 6]
```

Agora sim os elementos foram percorridos e o resultado foi armazenado em um novo vetor.

### `map` e `filter`

Existem vários métodos que permitem transformar iteradores. Dois dos mais importantes são `map` e `filter`.

O `map` transforma cada elemento utilizando uma closure:

```rust
let numbers = vec![1, 2, 3, 4];

let squares: Vec<i32> = numbers
    .iter()
    .map(|n| n * n)
    .collect();
```

O `filter` mantém apenas os elementos que satisfazem determinada condição:

```rust
let numbers = vec![1, 2, 3, 4, 5, 6];

let even: Vec<i32> = numbers
    .iter()
    .copied()
    .filter(|n| n % 2 == 0)
    .collect();
```

Aqui estamos utilizando `copied()` para transformar as referências produzidas por `iter()` em valores, já que `i32` implementa `Copy`.

A sequência de operações fica bastante clara:

1. Percorrer os números.
2. Copiar os valores.
3. Manter apenas os pares.
4. Coletar o resultado em um vetor.

E tudo isso sem escrever um único `for` ou `if`! Vejam como programação funcional é muito mais expressiva que sua opção imperativa.

### Outros métodos úteis

Além de `map` e `filter`, existem vários outros métodos interessantes.

`sum` calcula a soma dos elementos:

```rust
let numbers = vec![1, 2, 3, 4, 5];

let total: i32 = numbers.iter().sum();
```

`count` conta quantos elementos existem:

```rust
let count = numbers.iter().count();
```

`any` verifica se algum elemento satisfaz uma condição:

```rust
let has_even = numbers.iter().any(|n| n % 2 == 0);
```

`all` verifica se todos satisfazem:

```rust
let all_positive = numbers.iter().all(|n| *n > 0);
```

`find` devolve o primeiro elemento que satisfaz uma condição, utilizando `Option`:

```rust
let first_even = numbers.iter().find(|n| **n % 2 == 0);
```

`enumerate` permite acessar também o índice de cada elemento:

```rust
for (index, number) in numbers.iter().enumerate() {
    println!("{index}: {number}");
}
```

Esses são apenas alguns exemplos. A biblioteca padrão possui muitos outros métodos, vale a pena consultar a documentação do trait `Iterator`.

### Encadeando operações

O verdadeiro potencial dos iterators aparece quando combinamos várias operações em sequência.

Lembram do problema que apresentamos na introdução?

Vamos pegar os números pares de um vetor, multiplicar cada um por dois e somar o resultado:

```rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let total: i32 = numbers
        .iter()
        .filter(|n| **n % 2 == 0)
        .map(|n| n * 2)
        .sum();

    println!("{total}"); // 24
}
```

Repare como cada etapa descreve uma transformação diferente, dá para ler o código praticamente como um pseudocódigo: filtrar os pares, multiplicar por dois e somar tudo.

### E o desempenho?

Talvez vocês estejam pensando que todas essas closures e iterators adicionam um monte de overhead em comparação com escrever um `for` tradicional, como costuma acontecer em alguams linguagens funcionais. Felizmente, esse não é o caso.

Rust utiliza *monomorphization* para os genéricos e consegue otimizar essas abstrações durante a compilação. Em geral, iterators são compilados para código tão eficiente quanto uma implementação equivalente com loops manuais.

Esse tipo de facilidade é um dos pilares da linguagem é conhecida como *zero-cost abstractions*: conseguimos escrever código em alto nível sem necessariamente pagar por isso em tempo de execução.

# Juntando tudo
Agora que conhecemos as coleções e as ferramentas funcionais, podemos perceber como elas se complementam, principalmente porque é comum precisar percorrer coleções e modificar seus elementos. Por exemplo, podemos também utilizar iterators para selecionar e ordenar resultados, closures para definir critérios de filtragem e `Vec` para armazenar os resultados.

## Exercícios de Fixação

Esses são para treinar sua mente e te colocar para pensar, não precisa entregar. Façam os que sentirem que vão te ajudar.

### 1. Compila? Explique.

a)

```rust
fn main() {
    let numbers = vec![1, 2, 3];

    println!("{}", numbers[3]);
}
```

b)

```rust
fn main() {
    let mut numbers = vec![1, 2, 3];

    let first = &numbers[0];

    numbers.push(4);

    println!("{first}");
}
```

c)

```rust
fn main() {
    let numbers = vec![1, 2, 3];

    match numbers.get(10) {
        Some(number) => println!("{number}"),
        None => println!("Não existe"),
    }
}
```

Explique não apenas se compila, mas também o que acontece durante a execução (pode ser mentalmente).

### 2. Strings

Considere o código:

```rust
fn main() {
    let text = String::from("Olá");

    println!("{}", text.len());
    println!("{}", text[0]);
}
```

a) O código compila?

b) Qual seria o valor devolvido por `text.len()`?

c) Como podemos imprimir o primeiro `char` da string?

d) Qual é a diferença entre `bytes()` e `chars()`?

### 3. Contagem com `HashMap`

Implemente uma função:

```rust
fn frequencies(text: &str) -> HashMap<String, usize>
```

Ela deve receber um texto e devolver um `HashMap` com a quantidade de vezes que cada palavra aparece.

Não diferencie letras maiúsculas e minúsculas.

Experimente utilizar `entry` e `or_insert` em vez de fazer uma verificação manual com `contains_key`.

### 4. Entenda closures

Considere:

```rust
fn main() {
    let mut total = 0;

    let add = |number| {
        total += number;
    };

    add(10);
    add(20);

    println!("{total}");
}
```

a) O código compila?

b) Qual é o problema?

c) Qual modificação mínima permite que ele funcione?

d) Qual trait de closure está envolvido nesse comportamento?

### 5. Lazy Iterators

O que acontece quando executamos:

```rust
fn main() {
    let numbers = vec![1, 2, 3];

    numbers.iter().map(|n| {
        println!("{n}");
        n * 2
    });
}
```

a) Os números são impressos?

b) O que está faltando para que a operação seja executada?

c) Modifique o código para armazenar os resultados em um novo `Vec`.

### 6. Transforme em iterator

Temos a seguinte implementação:

```rust
fn even_numbers(numbers: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();

    for number in numbers {
        if number % 2 == 0 {
            result.push(*number);
        }
    }

    result
}
```

Reescreva a função utilizando `iter`, `filter`, `copied` e `collect`. Veja como ela fica mais clara.

### 7. `iter`, `iter_mut` ou `into_iter`?

Para cada situação, escolha qual método faz mais sentido e explique por quê:

a) Queremos imprimir todos os elementos de um vetor, mas continuar utilizando o vetor depois.

b) Queremos modificar todos os elementos de um vetor.

c) Queremos consumir um vetor e transferir seus elementos para outra estrutura.

d) Queremos calcular a soma de todos os números de um vetor sem consumi-lo.

## Aprofundamento

Caso queira se aprofundar mais, leia os capítulos 8 e 13 do livro *The Rust Programming Language*:

- Capítulo 8, coleções comuns: https://doc.rust-lang.org/book/ch08-00-common-collections.html
- Capítulo 13, closures e iterators: https://doc.rust-lang.org/book/ch13-00-functional-features.html

O capítulo 8 é especialmente importante para conhecer melhor as operações disponíveis em `Vec`, `String` e `HashMap`, são muitas para citar tudo explicitamente.

Já o capítulo 13 possui bastante conteúdo interessante sobre closures e iterators. Não tentem decorar todos os métodos disponíveis, a força dessa técnica é entender como eles funcionam e conseguir combinar diferentes operações.

# Projeto — Gerenciador de campeonatos

Crie um programa que gerencia um campeonato entre vários times. O programa deve permitir cadastrar equipes, registrar resultados de partidas e consultar a classificação geral.

Uma saída de exemplo para a classificação:

```text
CAMPEONATO

Classificação:
1. Blue FC       10 pts | 3V 1E 0D | SG: +7
2. Yellow FC      7 pts | 2V 1E 1D | SG: +3
3. Red FC         4 pts | 1V 1E 2D | SG: -2
4. Green FC       1 pts | 0V 1E 3D | SG: -8

Estatísticas:
Partidas disputadas: 8
Gols marcados: 24
Média de gols por partida: 3.0
```

O formato exato é livre, o importante é incluir as estatísticas.

### Requisitos
- Deve ser possível cadastrar equipes, sem permitir nomes duplicados.
- Deve ser possível registrar uma partida entre duas equipes cadastradas, informando o placar.
- Uma equipe não pode jogar contra ela mesma.
- Não deve ser possível registrar partidas envolvendo equipes inexistentes.
- Cada partida deve ser armazenada em um `Vec`.
- As estatísticas das equipes devem ser atualizadas conforme os resultados das partidas.
- Utilize um `HashMap` para relacionar o nome de cada equipe às suas estatísticas.
- Deve existir uma função que produza a classificação geral do campeonato.
- A classificação deve seguir os seguintes critérios, nesta ordem:
  1. Maior quantidade de pontos.
  2. Maior saldo de gols.
  3. Maior quantidade de gols marcados.
  4. Ordem alfabética do nome da equipe.
- A pontuação segue as regras tradicionais: vitória vale 3 pontos, empate vale 1 ponto e derrota não vale pontos.
- Deve ser possível consultar todas as partidas de uma equipe específica.
- Deve ser possível mostrar estatísticas gerais do campeonato, incluindo quantidade de partidas, gols marcados e média de gols por partida.
- Caso ainda não existam partidas, a média deve ser representada por `Option`, sem divisão por zero.
- Operações inválidas devem produzir mensagens apropriadas com `Result`, sem provocar `panic`.

### Programação funcional
Essa parte é especialmente importante nesta atividade: utilizem os recursos que acabamos de estudar para evitar implementações desnecessariamente manuais.

- Utilize `iter()` para percorrer coleções sem consumi-las.
- Utilize `filter()` para selecionar partidas e equipes que satisfaçam determinadas condições.
- Utilize `map()` para transformar elementos.
- Utilize `collect()` quando precisar produzir uma nova coleção a partir de um iterator.
- Utilize closures para definir os critérios de filtragem e ordenação.
- Utilize `sum()` para calcular estatísticas agregadas quando fizer sentido.
- Utilize `sort_by()` para ordenar a classificação utilizando os critérios apresentados (pesquise como funciona!).

**Não precisa utilizar todos os métodos em absolutamente todas as funções.** O importante é reconhecer onde eles te ajudam.

### Interface
A interface é livre, pode ser um menu interativo no terminal por exemplo.

Uma sugestão de operações:

```text
ADD_TEAM Blue FC
ADD_TEAM Yellow FC

RESULT Blue FC Yellow FC 2 1

TABLE
MATCHES Blue FC
STATS

QUIT
```

Dado que você decide a interface, ela deve ser documentada em um `README.md` junto da entrega. Basta explicar como utilizar cada operação, não precisa ser extensa.

### Desafios extras (opcionais)

- Implemente um filtro para mostrar somente partidas em que determinada equipe venceu.
- Mostre a equipe com mais vitórias, a equipe com mais gols marcados e a equipe com a melhor defesa.
- Mostre todas as equipes que ainda não perderam nenhuma partida.
- Implemente um relatório de confrontos diretos entre duas equipes.
- Permita cadastrar jogadores e associar os gols de cada partida aos seus respectivos autores, criando também um ranking de artilheiros.
- Implemente um modo de campeonato de turno e returno, impedindo que uma mesma combinação de equipes seja registrada mais de duas vezes na mesma configuração de mando de campo.

## Entrega

```text
semana5/
└── campeonato/
```

Dentro do seu diretório dessa semana.

O projeto deve poder ser executado normalmente utilizando `cargo run`.

Antes de escrever código, pode ajudar desenhar as estruturas no papel: onde ficam armazenadas as equipes, onde ficam as partidas, quais informações precisam ser calculadas e quais podem ser consultadas diretamente. Também pense um pouco sobre a modelagem em `enum`s e `struct`s que vocês vão usar.

Como sempre, não invente moda tentando buscar a solução mais curta ou mais sofisticada. Prefira código simples que você consiga explicar.
