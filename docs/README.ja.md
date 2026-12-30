# swinging-door

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803199-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803199)

センサーの測定値のうち重要なものだけを残します。最大誤差を超えることはありません。

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

これは、多少のノイズがある温度計の 1 日分で、毎秒 1 回の測定です：`cargo run --example sensor`。残った 14 個を直線で結ぶと、86,400 個のどれも 0.2 度より離れることはありません。

これは swinging door trending の独立した実装です。産業用のデータヒストリアンが使うアルゴリズムで、Python パッケージの [swinging-door](https://pypi.org/project/swinging-door/) にもあります。そのパッケージの移植ではなく、点の選び方も異なります。

## 使い方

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

`push` は測定値が届くたびに判断します。使うメモリは 400 バイト未満で、`std` もアロケータも不要です。すでにすべて揃っている場合は：

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## 約束すること

- 誤差が許容誤差を超えることはありません。浮動小数点数の丸めも含みます。[プレプリント](https://doi.org/10.5281/zenodo.25803199)では、2 つの条件のもとでこれを証明しています。許容誤差が 2⁻¹⁰²² 以上であることと、どの線の長さも、その最初の 2 つの測定値の間の時間の 2¹⁰²² 倍を超えないことです。実際のセンサーがこの条件を破ることはありません。10⁻¹⁷¹ と 10¹⁴⁹ のような時刻が混在すると、誤差が許容誤差より大きくなることがあります。
- 残すのは、正確な時刻と値を持つ実際の測定値です。新しい値を作り出すことはありません。
- 最初と最後の測定値は必ず残します。

## 従来のアルゴリズムとの比較

従来の方法は、収まらなくなった測定値の 1 つ前を、その直線がほかの測定値の近くを通るかを確かめずに残します。そのため、誤差が許容誤差の 2 倍近くになることがあります。

| 測定値 20,000 個、許容誤差 1 | 従来の方法 | このクレート | 可能な最小数 |
|---|---|---|---|
| なめらかな波 | 66、誤差 1.65 | 66 | 66 |
| ノイズのある階段 | 134、誤差 1.50 | 134 | 134 |
| ノイズのある波 | 131、誤差 1.68 | 174 | 107 |
| ランダムウォーク | 555、誤差 1.84 | 774 | 619 |
| 許容誤差より大きいノイズだけ | 7,250、誤差 1.86 | 9,209 | 8,803 |

このクレートの誤差が 1 を超えたことはありません。可能な最小数は、すべての測定値を事前に知ったうえで、同じ約束を守る場合のものです。再現するには：`python tests/data/kept.py table`。

## 論文

浮動小数点数でも許容誤差が守られることの証明とその二つの条件、そして従来のアルゴリズムの最大誤差は、[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) のプレプリント ["Swinging Door Trending and Its Tolerance: Sharp Error Bounds and a Floating-Point Guarantee"](https://doi.org/10.5281/zenodo.25803199)（2026 年、英語）にまとめてあります。

論文またはこのクレートを引用するときは、[CITATION.cff](../CITATION.cff) を使ってください。

## 使う前に

- **残す測定値は遅れて出てきます**。判断するには後続の測定値が必要だからです。変化がない間は何も返しません。`at_least_each(3600.0)` を使うと、少なくとも 1 時間に 1 つは残します。`finish` を呼ばずにプログラムが止まると、最後の区間が失われます。
- **許容誤差はセンサーのノイズより大きくしてください。** 小さいと、ほとんど何も省かれません。
- **測定の頻度をずっと高くすると、残す点が増えます。** 各線の終わりを見つけるために、残せる最後の測定値から最大 16 個先まで調べます。測定値が 100 万個のランダムウォークのシミュレーションでは、この制限がない場合より 40 % 多く残し、10,000 個では 2 % 多く残しました。
- **扱う値は 1 つです。** 複数ある場合は、それぞれに 1 つずつ使ってください。
- **時刻は `f64` です。** 1970 年からの秒数なら問題ありません。ナノ秒の場合は、先に最初の時刻を引いてください。
- 点の数を固定してグラフを描くには、[`lttb`](https://crates.io/crates/lttb) を使ってください。形を表す点を選びますが、誤差は制限しません。

## 速度

ほかの負荷が少しあるコンピュータで、百万個の測定値の処理に 34 ms かかります。[evenbench](https://github.com/fernandodilland/evenbench) で計測しました：`cargo bench`。

## テスト方法

正確な分数を使って Python で書いた別の版と、同じ測定値を残します。1,000 個の系列 5 つを、それぞれ 3 つの許容誤差で確かめました。約束は、非常に小さい数と非常に大きい数を含む何千もの無作為な系列でも、余裕を一切設けずに検査しています。

アルゴリズムは [E. H. Bristol](https://patents.google.com/patent/US4669097A/en) によるもので、特許は失効しています。直線がほかのすべての点の近くを通る点だけを残す考え方は、[Sklansky と Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X) によるものです。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/swinging-door/discussions) をご利用ください。

## ライセンス

[swinging-door](https://github.com/fernandodilland/swinging-door) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
