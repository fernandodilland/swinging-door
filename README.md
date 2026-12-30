# swinging-door

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803199-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803199)

Keeps only the readings of a sensor that matter, with a maximum error that is never
exceeded.

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

That is a day of a thermometer with some noise, one reading per second:
`cargo run --example sensor`. Join the 14 with straight lines, and none of the 86,400 is
more than 0.2 degrees away.

It is an independent implementation of swinging door trending, the algorithm that industrial
historians use, and that the Python package
[swinging-door](https://pypi.org/project/swinging-door/) has. It is not a port of that
package, and it chooses the points in another way.

## Usage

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

`push` decides as the readings arrive, with less than 400 bytes, without `std` and
without an allocator. If you already have all of them:

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## What it promises

- The error is never above the tolerance, including the rounding of floating-point numbers.
  The [preprint](https://doi.org/10.5281/zenodo.25803199) proves it with two conditions: the
  tolerance is at least 2⁻¹⁰²², and no line lasts more than 2¹⁰²² times the time between its
  first two readings. No real sensor breaks them. If there are times such as 10⁻¹⁷¹ and
  10¹⁴⁹ together, the error can be larger.
- What it keeps are readings, with their exact time and value. It does not invent any.
- The first and the last one are always kept.

## Against the classic algorithm

The classic one keeps the reading before the one that does not fit, without checking that
its line is near the others. So its error can be almost twice the tolerance:

| 20,000 readings, tolerance of 1 | Classic | This crate | The fewest possible |
|---|---|---|---|
| A smooth wave | 66, error of 1.65 | 66 | 66 |
| Steps with noise | 134, error of 1.50 | 134 | 134 |
| A wave with noise | 131, error of 1.68 | 174 | 107 |
| A random walk | 555, error of 1.84 | 774 | 619 |
| Only noise, larger than the tolerance | 7,250, error of 1.86 | 9,209 | 8,803 |

The error of this crate was never above 1. The fewest possible are for that same promise,
knowing all the readings beforehand. To repeat it: `python tests/data/kept.py table`.

## Paper

The proof that the tolerance is kept with floating-point numbers, with its two conditions,
and the largest errors of the classic algorithm are in a preprint by
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Swinging Door Trending and Its Tolerance: Sharp Error Bounds and a Floating-Point Guarantee"](https://doi.org/10.5281/zenodo.25803199), 2026.

To cite the paper or this crate, use [CITATION.cff](CITATION.cff).

## Before you use it

- **Kept readings come late**, because it needs the following ones to decide. While nothing
  changes, it returns nothing: `at_least_each(3600.0)` keeps at least one per hour. If the
  program stops without calling `finish`, you lose the last stretch.
- **Give it a tolerance above the noise of the sensor.** With one below, it hardly leaves
  anything out.
- **If you measure much more often, it keeps more points.** To find the end of each line, it
  looks up to 16 readings past the last one that could be kept. In a simulated random walk
  with a million readings, it kept 40 % more than without that limit, and with 10,000, 2 %
  more.
- **It is for one value.** With several, use one door for each.
- **The times are `f64`.** Seconds since 1970 are fine. For nanoseconds, subtract the first
  one before.
- To draw a chart with a fixed number of points, use
  [`lttb`](https://crates.io/crates/lttb), which chooses the ones that show the shape but
  does not limit the error.

## Speed

A million readings take 34 ms, on a computer with some other load. Measured with
[evenbench](https://github.com/fernandodilland/evenbench): `cargo bench`.

## How it is tested

It keeps the same readings as another version, written in Python with exact fractions, in
five series of 1,000 with three tolerances each. The promise is also checked, without any
margin, in thousands of random series, with very small and very large numbers.

The algorithm is from [E. H. Bristol](https://patents.google.com/patent/US4669097A/en), and
the patent has expired. Keeping only points whose line is near all the others is from
[Sklansky and Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X).

## Minimum supported Rust version

Rust 1.88. The crate has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/swinging-door/discussions) for questions.

## License

[swinging-door](https://github.com/fernandodilland/swinging-door) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
