//! Compresses a day of readings of a thermometer, one per second.
//!
//! ```sh
//! cargo run --release --example sensor
//! ```
use swinging_door::{SwingingDoor, interpolate};

const TOLERANCE: f64 = 0.2;

/// Warmer in the afternoon, with an oven from ten to eleven and the noise of the sensor.
fn temperature(second: u32) -> f64 {
    let time = f64::from(second);
    let day = 18.0 - 6.0 * (time / 86_400.0 * std::f64::consts::TAU).cos();
    let oven = if (36_000..39_600).contains(&second) {
        9.0
    } else {
        0.0
    };
    let noise = f64::from(second.wrapping_mul(2_654_435_761) >> 16) / 65_536.0 - 0.5;
    day + oven + 0.2 * noise
}

fn main() -> Result<(), swinging_door::Error> {
    let mut kept = Vec::new();
    let mut door = SwingingDoor::new(TOLERANCE)?;
    for second in 0..86_400 {
        // Here you would send or store what it returns.
        kept.extend(door.push(f64::from(second), temperature(second))?);
    }
    kept.extend(door.finish());

    let errors = (0..86_400).filter_map(|second| {
        Some((interpolate(&kept, f64::from(second))? - temperature(second)).abs())
    });
    println!("86400 readings, {} kept", kept.len());
    println!(
        "largest error: {:.4}, with a tolerance of {TOLERANCE}",
        errors.fold(0.0, f64::max)
    );
    Ok(())
}
