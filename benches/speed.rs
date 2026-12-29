//! How long it takes to go through a million readings.
//!
//! ```sh
//! cargo bench
//! ```
use evenbench::{Comparison, Rng};
use std::hint::black_box;
use std::time::Duration;
use swinging_door::compress;

fn main() {
    let wave = |rng: &mut Rng| -> Vec<(f64, f64)> {
        (0..1_000_000)
            .map(f64::from)
            .map(|time| (time, 10.0 * (time / 200.0).sin() + 0.6 * rng.f64()))
            .collect()
    };
    let report = Comparison::new("1000000 readings", wave)
        .arm("only read them", |readings| {
            readings
                .iter()
                .filter(|reading| black_box(**reading).1 > 0.0)
                .count()
        })
        .arm("swinging-door", |readings| {
            compress(readings.iter().copied(), 0.5).map(Iterator::count)
        })
        .time_limit(Duration::from_secs(5))
        .rounds(20)
        .run();
    println!("{report}");
}
