# swinging-door

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)

Guarda solo las lecturas de un sensor que importan, con un error máximo que nunca se rebasa.

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

Es un día de un termómetro con algo de ruido, una lectura por segundo:
`cargo run --example sensor`. Une las 14 con rectas, y ninguna de las 86,400 queda a más de
0.2 grados.

Es una implementación independiente de *swinging door trending*, el algoritmo que usan los
historiadores industriales, y que tiene el paquete de Python
[swinging-door](https://pypi.org/project/swinging-door/). No es una traducción de ese
paquete, y cambia en una cosa: aquí la tolerancia es una promesa.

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

`push` decide conforme llegan las lecturas, con menos de 400 bytes, sin `std` y sin memoria
dinámica. Si ya las tienes completas:

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## Qué promete

- El error nunca pasa de la tolerancia, incluido el redondeo de los números de punto
  flotante.
- Lo que guarda son lecturas, con su tiempo y su valor exactos. No inventa ninguna.
- La primera y la última siempre se guardan.

## Frente al algoritmo clásico

El clásico guarda la lectura anterior a la que ya no cabe, sin comprobar que su recta pase
cerca de las demás. Por eso su error puede ser casi el doble de la tolerancia:

| 20,000 lecturas, tolerancia de 1 | Clásico | Esta biblioteca | Las menos posibles |
|---|---|---|---|
| Una onda suave | 66, error de 1.65 | 66 | 66 |
| Escalones con ruido | 134, error de 1.50 | 134 | 134 |
| Una onda con ruido | 131, error de 1.68 | 174 | 107 |
| Una caminata al azar | 555, error de 1.84 | 774 | 619 |
| Puro ruido, mayor que la tolerancia | 7,250, error de 1.86 | 9,209 | 8,803 |

El error de esta biblioteca nunca pasó de 1. Las menos posibles son para esa misma promesa,
conociendo de antemano todas las lecturas. Para repetirlo:
`python tests/data/kept.py table`.

## Antes de usarla

- **Las lecturas guardadas llegan tarde**, porque necesita las siguientes para decidir.
  Mientras nada cambia, no devuelve nada: `at_least_each(3600.0)` guarda al menos una por
  hora. Si el programa se detiene sin llamar a `finish`, pierdes el último tramo.
- **Dale una tolerancia mayor que el ruido del sensor.** Con una menor, casi no quita nada.
- **Es para un solo valor.** Con varios, usa una puerta para cada uno.
- **Los tiempos son `f64`.** Los segundos desde 1970 funcionan bien. Con nanosegundos, resta
  antes el primero.
- Para dibujar una gráfica con un número fijo de puntos, usa
  [`lttb`](https://crates.io/crates/lttb), que elige los que muestran la forma pero no limita
  el error.

## Velocidad

Un millón de lecturas tarda 34 ms, en una computadora con otra carga. Medido con
[evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

## Cómo se prueba

Guarda las mismas lecturas que otra versión, escrita en Python con fracciones exactas, en
cinco series de 1,000 con tres tolerancias cada una. La promesa también se comprueba, sin
ningún margen, en miles de series al azar, con números desde los más chicos hasta los más
grandes.

El algoritmo es de [E. H. Bristol](https://patents.google.com/patent/US4669097A/en), y la
patente ya venció. Guardar solo puntos cuya recta pasa cerca de los demás es de
[Sklansky y Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X).

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/swinging-door/discussions) para las preguntas.

## Licencia

[swinging-door](https://github.com/fernandodilland/swinging-door) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
