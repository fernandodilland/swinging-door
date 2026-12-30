# swinging-door

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![crates.io downloads](https://img.shields.io/crates/d/swinging-door?style=social&logo=rust)](https://crates.io/crates/swinging-door)
[![docs.rs](https://img.shields.io/docsrs/swinging-door?style=social&logo=docsdotrs)](https://docs.rs/swinging-door)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/swinging-door/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/swinging-door/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25803199-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25803199)

只保留传感器读数中重要的部分，误差绝不会超过设定的最大值。

```text
86400 readings, 14 kept
largest error: 0.1986, with a tolerance of 0.2
```

这是一支带有少量噪声的温度计一天的数据，每秒一个读数：`cargo run --example sensor`。用直线把这 14 个点连起来，86,400 个读数中没有一个偏离超过 0.2 度。

这是 swinging door trending（旋转门趋势算法）的独立实现，工业历史数据库使用这种算法，Python 包 [swinging-door](https://pypi.org/project/swinging-door/) 也提供了它。本 crate 不是那个包的移植，选择点的方式也不同。

## 用法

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

`push` 在读数到达时作出决定，占用不到 400 字节，不需要 `std`，也不需要分配器。如果你已经有了全部读数：

```rust
let kept = swinging_door::compress(readings, 0.5)?.collect::<Result<Vec<_>, _>>()?;

swinging_door::interpolate(&kept, 1234.5); // the value at any time
```

## 它的承诺

- 误差绝不会超过容差，包括浮点数的舍入误差。[预印本](https://doi.org/10.5281/zenodo.25803199)在两个条件下证明了这一点：容差不小于 2⁻¹⁰²²；任何一条线的时长都不超过其前两个读数间隔的 2¹⁰²² 倍。真实的传感器不会违反这些条件。如果 10⁻¹⁷¹ 和 10¹⁴⁹ 这样的时间同时出现，误差可能超过容差。
- 它保留的都是真实读数，时间和数值原样不变。它不会编造任何读数。
- 第一个和最后一个读数始终保留。

## 与经典算法比较

经典算法会保留放不下的那个读数之前的一个，而不检查它的连线是否靠近其他读数。因此它的误差可能接近容差的两倍：

| 20,000 个读数，容差为 1 | 经典算法 | 本 crate | 可能的最少数量 |
|---|---|---|---|
| 平滑的波形 | 66，误差 1.65 | 66 | 66 |
| 带噪声的阶梯 | 134，误差 1.50 | 134 | 134 |
| 带噪声的波形 | 131，误差 1.68 | 174 | 107 |
| 随机游走 | 555，误差 1.84 | 774 | 619 |
| 只有大于容差的噪声 | 7,250，误差 1.86 | 9,209 | 8,803 |

本 crate 的误差从未超过 1。可能的最少数量是指在事先知道所有读数的情况下遵守同样的承诺。要重现结果：`python tests/data/kept.py table`。

## 论文

在浮点数下误差不超过容差的证明及其两个条件，以及经典算法的最大误差，见 [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) 的预印本 ["Swinging Door Trending and Its Tolerance: Sharp Error Bounds and a Floating-Point Guarantee"](https://doi.org/10.5281/zenodo.25803199)（2026 年，英文）。

引用论文或这个 crate 时，请使用 [CITATION.cff](../CITATION.cff)。

## 使用之前

- **保留的读数会延迟给出**，因为它需要后面的读数才能决定。只要没有变化，它就什么也不返回：`at_least_each(3600.0)` 每小时至少保留一个。如果程序没有调用 `finish` 就停止，会丢失最后一段。
- **容差要大于传感器的噪声。** 如果小于噪声，它几乎不会省略任何读数。
- **如果测量频率高得多，保留的点也会更多。** 为了找到每条线的终点，它最多查看最后一个可保留读数之后的 16 个读数。在一次有 100 万个读数的随机游走模拟中，它比没有这个限制时多保留 40%；有 10,000 个读数时多保留 2%。
- **它只处理一个数值。** 如果有多个，请为每个数值各用一个。
- **时间是 `f64`。** 使用自 1970 年以来的秒数没有问题。如果是纳秒，请先减去第一个时间。
- 要用固定数量的点绘制图表，请使用 [`lttb`](https://crates.io/crates/lttb)，它会选择能表现形状的点，但不限制误差。

## 速度

在一台有少量其他负载的计算机上，处理一百万个读数需要 34 ms。使用 [evenbench](https://github.com/fernandodilland/evenbench) 测得：`cargo bench`。

## 它是如何测试的

它保留的读数与另一个用 Python 和精确分数编写的版本相同，测试使用了五个各含 1,000 个读数的序列，每个序列三种容差。这项承诺还在数千个随机序列上进行了检查，不留任何余量，其中既有非常小的数，也有非常大的数。

算法出自 [E. H. Bristol](https://patents.google.com/patent/US4669097A/en)，专利已经过期。只保留连线靠近所有其他点的点，这一思路出自 [Sklansky 和 Gonzalez (1980)](https://doi.org/10.1016/0031-3203(80)90031-X)。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/swinging-door/discussions) 提问。

## 许可证

[swinging-door](https://github.com/fernandodilland/swinging-door) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
