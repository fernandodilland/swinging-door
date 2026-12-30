# swinging-door

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803199-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803199)

Ne garde que les mesures d'un capteur qui comptent, avec une erreur maximale jamais dépassée.

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

C'est une journée d'un thermomètre avec un peu de bruit, une mesure par seconde :
`cargo run --example sensor`. Reliez les 14 par des droites, et aucune des 86 400 ne s'en écarte
de plus de 0,2 degré.

C'est une implémentation indépendante du swinging door trending, l'algorithme qu'utilisent
les historiens de données industriels, et que propose le paquet Python
[swinging-door](https://pypi.org/project/swinging-door/). Ce n'est pas un portage de ce
paquet, et il choisit les points d'une autre façon.

## Utilisation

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

`push` décide au fur et à mesure que les mesures arrivent, avec moins de 400 octets, sans `std`
et sans allocateur. Si vous les avez déjà toutes :

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## Ce qu'il promet

- L'erreur ne dépasse jamais la tolérance, y compris l'arrondi des nombres à virgule
  flottante. La [prépublication](https://doi.org/10.5281/zenodo.25803199) le démontre sous
  deux conditions : la tolérance est d'au moins 2⁻¹⁰²², et aucune ligne ne dure plus de
  2¹⁰²² fois le temps entre ses deux premières mesures. Aucun capteur réel ne les enfreint.
  Si des temps comme 10⁻¹⁷¹ et 10¹⁴⁹ se côtoient, l'erreur peut être plus grande.
- Ce qu'il garde, ce sont des mesures, avec leur temps et leur valeur exacts. Il n'en invente
  aucune.
- La première et la dernière sont toujours gardées.

## Face à l'algorithme classique

Le classique garde la mesure qui précède celle qui ne convient pas, sans vérifier que sa droite
passe près des autres. Son erreur peut donc atteindre presque le double de la tolérance :

| 20 000 mesures, tolérance de 1 | Classique | Ce crate | Le minimum possible |
|---|---|---|---|
| Une onde lisse | 66, erreur de 1,65 | 66 | 66 |
| Des marches avec du bruit | 134, erreur de 1,50 | 134 | 134 |
| Une onde avec du bruit | 131, erreur de 1,68 | 174 | 107 |
| Une marche aléatoire | 555, erreur de 1,84 | 774 | 619 |
| Du bruit seul, supérieur à la tolérance | 7 250, erreur de 1,86 | 9 209 | 8 803 |

L'erreur de ce crate n'a jamais dépassé 1. Le minimum possible vaut pour cette même promesse, en
connaissant toutes les mesures à l'avance. Pour le reproduire :
`python tests/data/kept.py table`.

## Article

La démonstration que la tolérance est respectée avec des nombres à virgule flottante, avec
ses deux conditions, et les erreurs maximales de l'algorithme classique se trouvent dans une
prépublication de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) : ["Swinging Door Trending and Its Tolerance: Sharp Error Bounds and a Floating-Point Guarantee"](https://doi.org/10.5281/zenodo.25803199), 2026 (en anglais).

Pour citer l'article ou ce crate, utilisez [CITATION.cff](../CITATION.cff).

## Avant de l'utiliser

- **Les mesures gardées arrivent en retard**, car il a besoin des suivantes pour décider. Tant
  que rien ne change, il ne renvoie rien : `at_least_each(3600.0)` en garde au moins une par
  heure. Si le programme s'arrête sans appeler `finish`, vous perdez le dernier tronçon.
- **Donnez-lui une tolérance supérieure au bruit du capteur.** Avec une valeur inférieure, il
  n'écarte presque rien.
- **Si vous mesurez beaucoup plus souvent, il garde plus de points.** Pour trouver la fin de
  chaque ligne, il regarde jusqu'à 16 mesures après la dernière qui pourrait être gardée.
  Dans une marche aléatoire simulée d'un million de mesures, il en a gardé 40 % de plus que
  sans cette limite, et avec 10 000, 2 % de plus.
- **Il traite une seule valeur.** Avec plusieurs, utilisez une porte pour chacune.
- **Les temps sont des `f64`.** Des secondes depuis 1970 conviennent. Pour des nanosecondes,
  soustrayez d'abord la première.
- Pour tracer un graphique avec un nombre fixe de points, utilisez [`lttb`](https://crates.io/crates/lttb), qui choisit ceux qui
  montrent la forme mais ne limite pas l'erreur.

## Vitesse

Un million de mesures prend 34 ms, sur un ordinateur ayant une autre charge légère. Mesuré avec
[evenbench](https://github.com/fernandodilland/evenbench) : `cargo bench`.

## Comment il est testé

Il garde les mêmes mesures qu'une autre version, écrite en Python avec des fractions
exactes, sur cinq séries de 1 000 avec trois tolérances chacune. La promesse est aussi
vérifiée, sans aucune marge, sur des milliers de séries aléatoires, avec des nombres très
petits et très grands.

L'algorithme est de [E. H. Bristol](https://patents.google.com/patent/US4669097A/en), et le brevet a expiré. Ne garder que des points dont
la droite passe près de tous les autres vient de [Sklansky et Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X).

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/swinging-door/discussions) pour
vos questions.

## Licence

[swinging-door](https://github.com/fernandodilland/swinging-door) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
