# swinging-door

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)

Behält nur die Messwerte eines Sensors, auf die es ankommt, mit einem maximalen Fehler, der nie
überschritten wird.

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

Das ist ein Tag eines Thermometers mit etwas Rauschen, ein Messwert pro Sekunde:
`cargo run --example sensor`. Verbinde die 14 mit geraden Linien, und keiner der 86.400 ist mehr
als 0,2 Grad entfernt.

Es ist eine unabhängige Implementierung von Swinging Door Trending, dem Algorithmus, den
industrielle Datenarchive (Historians) verwenden und den das Python-Paket [swinging-door](https://pypi.org/project/swinging-door/) hat. Es ist keine
Portierung dieses Pakets und unterscheidet sich in einem Punkt: Hier ist die Toleranz ein
Versprechen.

## Verwendung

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

`push` entscheidet, während die Messwerte eintreffen, mit weniger als 400 Bytes, ohne `std` und
ohne Allokator. Wenn du schon alle hast:

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## Was es verspricht

- Der Fehler liegt nie über der Toleranz, einschließlich der Rundung der Gleitkommazahlen.
- Was es behält, sind Messwerte mit ihrer genauen Zeit und ihrem genauen Wert. Es erfindet
  keine.
- Der erste und der letzte werden immer behalten.

## Gegenüber dem klassischen Algorithmus

Der klassische behält den Messwert vor dem, der nicht passt, ohne zu prüfen, ob dessen Linie nahe
an den anderen liegt. Sein Fehler kann daher fast doppelt so groß wie die Toleranz sein:

| 20.000 Messwerte, Toleranz von 1 | Klassisch | Dieses Crate | So wenige wie möglich |
|---|---|---|---|
| Eine glatte Welle | 66, Fehler von 1,65 | 66 | 66 |
| Stufen mit Rauschen | 134, Fehler von 1,50 | 134 | 134 |
| Eine Welle mit Rauschen | 131, Fehler von 1,68 | 174 | 107 |
| Eine Zufallsbewegung | 555, Fehler von 1,84 | 774 | 619 |
| Nur Rauschen, größer als die Toleranz | 7.250, Fehler von 1,86 | 9.209 | 8.803 |

Der Fehler dieses Crates lag nie über 1. So wenige wie möglich gilt für dasselbe Versprechen,
wenn alle Messwerte im Voraus bekannt sind. Zum Wiederholen: `python tests/data/kept.py table`.

## Bevor du es verwendest

- **Behaltene Messwerte kommen verspätet**, weil es die folgenden braucht, um zu entscheiden.
  Solange sich nichts ändert, gibt es nichts zurück: `at_least_each(3600.0)` behält mindestens
  einen pro Stunde. Endet das Programm, ohne `finish` aufzurufen, verlierst du den letzten
  Abschnitt.
- **Gib ihm eine Toleranz über dem Rauschen des Sensors.** Mit einer darunter lässt es kaum etwas
  weg.
- **Es ist für einen Wert.** Bei mehreren nimm eine Tür für jeden.
- **Die Zeiten sind `f64`.** Sekunden seit 1970 sind in Ordnung. Bei Nanosekunden zieh vorher den
  ersten Wert ab.
- Um ein Diagramm mit einer festen Zahl von Punkten zu zeichnen, nimm [`lttb`](https://crates.io/crates/lttb), das die Punkte wählt,
  die die Form zeigen, aber den Fehler nicht begrenzt.

## Geschwindigkeit

Eine Million Messwerte dauert 34 ms, auf einem Computer mit etwas anderer Last. Gemessen mit
[evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

## Wie es getestet wird

Es behält dieselben Messwerte wie eine andere Version, die in Python mit exakten Brüchen
geschrieben ist, in fünf Reihen von 1.000 mit je drei Toleranzen. Das Versprechen wird auch ohne
jeden Spielraum in Tausenden zufälliger Reihen geprüft, mit Zahlen von den kleinsten bis zu den
größten.

Der Algorithmus stammt von [E. H. Bristol](https://patents.google.com/patent/US4669097A/en), und das Patent ist abgelaufen. Nur Punkte zu
behalten, deren Linie nahe an allen anderen liegt, stammt von
[Sklansky und Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X).

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/swinging-door/discussions) für
Fragen.

## Lizenz

[swinging-door](https://github.com/fernandodilland/swinging-door) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
