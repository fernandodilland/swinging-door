# swinging-door

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803199-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803199)

Guarda só as leituras de um sensor que importam, com um erro máximo que nunca é ultrapassado.

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

É um dia de um termômetro com algum ruído, uma leitura por segundo:
`cargo run --example sensor`. Una as 14 com linhas retas, e nenhuma das 86.400 fica a mais de
0,2 grau de distância.

É uma implementação independente do swinging door trending, o algoritmo que os historiadores
industriais usam, e que o pacote de Python
[swinging-door](https://pypi.org/project/swinging-door/) tem. Não é uma tradução desse
pacote, e escolhe os pontos de outra forma.

## Uso

```sh
cargo add swinging-door
```

```rust
use swinging_door::SwingingDoor;

let mut door = SwingingDoor::new(0.5)?; // the largest error that you accept
for (time, value) in readings {
    if let Some(kept) = door.push(time, value)? {
        store(kept);
    }
}
door.finish().for_each(store); // the last ones
```

`push` decide à medida que as leituras chegam, com menos de 400 bytes, sem `std` e sem
alocador. Se você já tem todas:

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## O que promete

- O erro nunca passa da tolerância, incluindo o arredondamento dos números de ponto
  flutuante. O [preprint](https://doi.org/10.5281/zenodo.25803199) demonstra isso com duas
  condições: que a tolerância seja de 2⁻¹⁰²² ou mais, e que nenhuma linha dure mais de 2¹⁰²²
  vezes o tempo entre as suas duas primeiras leituras. Nenhum sensor real as quebra. Se
  tempos como 10⁻¹⁷¹ e 10¹⁴⁹ aparecerem juntos, o erro pode ser maior.
- O que ele guarda são leituras, com seu tempo e valor exatos. Não inventa nenhuma.
- A primeira e a última são sempre guardadas.

## Diante do algoritmo clássico

O clássico guarda a leitura anterior à que não cabe, sem verificar se a linha dela passa perto
das outras. Por isso, o erro dele pode ser quase o dobro da tolerância:

| 20.000 leituras, tolerância de 1 | Clássico | Este crate | O mínimo possível |
|---|---|---|---|
| Uma onda suave | 66, erro de 1,65 | 66 | 66 |
| Degraus com ruído | 134, erro de 1,50 | 134 | 134 |
| Uma onda com ruído | 131, erro de 1,68 | 174 | 107 |
| Um passeio aleatório | 555, erro de 1,84 | 774 | 619 |
| Só ruído, maior que a tolerância | 7.250, erro de 1,86 | 9.209 | 8.803 |

O erro deste crate nunca passou de 1. O mínimo possível é para essa mesma promessa, conhecendo
todas as leituras de antemão. Para repetir: `python tests/data/kept.py table`.

## Artigo

A demonstração de que a tolerância é respeitada com números de ponto flutuante, com as suas
duas condições, e os erros máximos do algoritmo clássico estão em um preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Swinging Door Trending and Its Tolerance: Sharp Error Bounds and a Floating-Point Guarantee"](https://doi.org/10.5281/zenodo.25803199), 2026 (em inglês).

Para citar o artigo ou este crate, use [CITATION.cff](../CITATION.cff).

## Antes de usar

- **As leituras guardadas chegam com atraso**, porque ele precisa das seguintes para decidir.
  Enquanto nada muda, não devolve nada: `at_least_each(3600.0)` guarda pelo menos uma por hora.
  Se o programa parar sem chamar `finish`, você perde o último trecho.
- **Dê uma tolerância acima do ruído do sensor.** Com uma abaixo, quase nada é deixado de fora.
- **Se você medir com muito mais frequência, ele guarda mais pontos.** Para encontrar o fim
  de cada linha, ele olha até 16 leituras depois da última que poderia ser guardada. Em um
  passeio aleatório simulado com um milhão de leituras, guardou 40 % a mais do que sem esse
  limite, e com 10.000, 2 % a mais.
- **É para um só valor.** Com vários, use uma porta para cada um.
- **Os tempos são `f64`.** Segundos desde 1970 funcionam bem. Com nanossegundos, subtraia antes
  o primeiro.
- Para desenhar um gráfico com um número fixo de pontos, use o [`lttb`](https://crates.io/crates/lttb), que escolhe os que mostram
  a forma, mas não limita o erro.

## Velocidade

Um milhão de leituras leva 34 ms, em um computador com alguma outra carga. Medido com [evenbench](https://github.com/fernandodilland/evenbench):
`cargo bench`.

## Como é testado

Guarda as mesmas leituras que outra versão, escrita em Python com frações exatas, em cinco
séries de 1.000 com três tolerâncias cada. A promessa também é verificada, sem nenhuma
margem, em milhares de séries aleatórias, com números muito pequenos e muito grandes.

O algoritmo é de [E. H. Bristol](https://patents.google.com/patent/US4669097A/en), e a patente expirou. Guardar só pontos cuja linha passa
perto de todos os outros é de [Sklansky e Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X).

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/swinging-door/discussions) para
perguntas.

## Licença

O [swinging-door](https://github.com/fernandodilland/swinging-door) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
