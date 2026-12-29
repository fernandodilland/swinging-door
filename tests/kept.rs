//! Which readings are kept, and how far the rest are.
#![allow(clippy::float_cmp, clippy::cast_precision_loss)]
use proptest::prelude::*;
use swinging_door::{Error, SwingingDoor, compress, interpolate};

type Reading = (f64, f64);

fn all(readings: &[Reading], tolerance: f64) -> Vec<Reading> {
    compress(readings.iter().copied(), tolerance)
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// If `a - b` is at most `limit`, without rounding: the difference is `sum + error`, as in
/// the exact sum of Knuth.
fn exactly_within(a: f64, b: f64, limit: f64) -> bool {
    let sum = a - b;
    let part = sum - a;
    let error = (a - (sum - part)) + (-b - part);
    sum < limit || sum == limit && error <= 0.0
}

fn check(readings: &[Reading], kept: &[Reading], tolerance: f64) {
    for (time, value) in readings {
        let line = interpolate(kept, *time).unwrap();
        let near =
            exactly_within(line, *value, tolerance) && exactly_within(*value, line, tolerance);
        assert!(near, "{line} for {value} at {time}, with {tolerance}");
    }
    let mut rest = readings.iter();
    assert!(
        kept.iter().all(|one| rest.any(|other| one == other)),
        "they are not readings"
    );
    assert_eq!(
        (kept.first(), kept.last()),
        (readings.first(), readings.last())
    );
}

/// The same readings as another version, written in Python with exact fractions.
#[test]
fn same_as_with_exact_fractions() {
    let mut lines = include_str!("data/kept.txt").lines();
    let mut count = 0;
    while let Some(line) = lines.next() {
        let readings: Vec<Reading> = line
            .split(' ')
            .map(|reading| reading.split_once(':').unwrap())
            .map(|(time, value)| (time.parse().unwrap(), value.parse().unwrap()))
            .collect();
        assert_eq!(readings.len(), 1000);
        for _ in 0..3 {
            let (tolerance, places) = lines.next().unwrap().split_once(' ').unwrap();
            let expected: Vec<_> = places
                .split(' ')
                .map(|place| readings[place.parse::<usize>().unwrap()])
                .collect();
            let tolerance = tolerance.parse().unwrap();
            let kept = all(&readings, tolerance);
            assert_eq!(kept, expected, "with {tolerance}");
            check(&readings, &kept, tolerance);
            count += 1;
        }
    }
    assert_eq!(count, 15);
}

#[test]
fn few_readings() {
    assert_eq!(all(&[], 1.0), []);
    assert_eq!(all(&[(5.0, 3.0)], 1.0), [(5.0, 3.0)]);
    assert_eq!(
        all(&[(5.0, 3.0), (6.0, 3.0)], 1.0),
        [(5.0, 3.0), (6.0, 3.0)]
    );
    let flat: Vec<_> = (0..1000).map(|time| (f64::from(time), 3.0)).collect();
    assert_eq!(all(&flat, 1.0), [(0.0, 3.0), (999.0, 3.0)]);
    // With this tolerance, a floating point number cannot say if they are on a line.
    let large: Vec<_> = (0..20).map(|time| (f64::from(time), 1e16)).collect();
    assert_eq!(all(&large, 0.5), large);
}

/// It answers as soon as no line is possible, and looks for 16 readings if one is.
#[test]
fn how_long_it_waits() {
    let mut door = SwingingDoor::new(1.0).unwrap();
    let answers = [(0.0, 0.0), (1.0, 0.0), (2.0, 50.0)].map(|(time, value)| door.push(time, value));
    assert_eq!(
        answers,
        [Ok(Some((0.0, 0.0))), Ok(None), Ok(Some((1.0, 0.0)))]
    );

    let hill = |high: u8| -> Vec<_> {
        let top = (1..=high).map(|time| (100.0 + f64::from(time), 1.5));
        let ends = |time, value| core::iter::once((time, value));
        ends(0.0, 0.0)
            .chain(ends(100.0, 0.0))
            .chain(top)
            .chain(ends(120.0, 0.9))
            .collect()
    };
    assert_eq!(all(&hill(15), 1.0), [(0.0, 0.0), (120.0, 0.9)]);
    assert_eq!(all(&hill(16), 1.0)[1], (100.0, 0.0));
}

/// The slopes are infinite here.
#[test]
fn times_that_are_too_near() {
    let readings = [(0.0, 0.0), (1e-320, 1.0), (2e-320, 3.0), (3e-320, 3.0)];
    check(&readings, &all(&readings, 0.1), 0.1);
}

#[test]
fn at_least_each_time() {
    let mut door = SwingingDoor::new(1.0).unwrap().at_least_each(60.0);
    let mut kept = Vec::new();
    for time in (0..1000).step_by(7) {
        kept.extend(door.push(f64::from(time), 3.0).unwrap());
    }
    // It is known with the next one, 7 later.
    assert_eq!(kept.len(), 1 + 994 / 56);
    kept.extend(door.finish());
    assert!(
        kept.windows(2)
            .all(|pair| pair[1].0 - pair[0].0 == 56.0 || pair[1].0 == 994.0)
    );
    // Exactly that time is not too much.
    let flat = (0..10).map(|time| (f64::from(time) * 10.0, 3.0));
    let mut door = SwingingDoor::new(1.0).unwrap().at_least_each(30.0);
    let kept: Vec<_> = flat
        .filter_map(|(time, value)| door.push(time, value).unwrap())
        .collect();
    assert_eq!(kept, [(0.0, 3.0), (30.0, 3.0), (60.0, 3.0)]);
    // Each of them when they are farther apart.
    let mut door = SwingingDoor::new(1.0).unwrap().at_least_each(0.5);
    let kept = (0..10)
        .filter_map(|time| door.push(f64::from(time), 3.0).unwrap())
        .count();
    assert_eq!(kept + door.finish().count(), 10);
}

#[test]
fn what_is_not_valid() {
    for tolerance in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(SwingingDoor::new(tolerance).unwrap_err(), Error::Tolerance);
        assert_eq!(compress([], tolerance).unwrap_err(), Error::Tolerance);
    }
    let mut door = SwingingDoor::new(1.0).unwrap();
    assert_eq!(door.push(f64::NAN, 1.0), Err(Error::Number));
    assert_eq!(door.push(0.0, f64::INFINITY), Err(Error::Number));
    assert_eq!(door.push(0.0, -1e200), Err(Error::Number));
    assert_eq!(door.push(1.0, 5.0), Ok(Some((1.0, 5.0))));
    // After the first, after one that can be kept, and after one that cannot.
    assert_eq!(door.push(1.0, 5.0), Err(Error::Time));
    assert_eq!(door.push(2.0, 5.0), Ok(None));
    assert_eq!(door.push(2.0, 5.0), Err(Error::Time));
    assert_eq!(door.push(3.0, 7.5), Ok(None));
    assert_eq!(door.push(2.5, 5.0), Err(Error::Time));
    assert_eq!(door.finish().collect::<Vec<_>>(), [(2.0, 5.0), (3.0, 7.5)]);

    let mut some = compress([(1.0, 1.0), (1.0, 2.0), (2.0, 9.0)], 1.0).unwrap();
    assert_eq!(some.next(), Some(Ok((1.0, 1.0))));
    assert_eq!(some.next(), Some(Err(Error::Time)));
    assert_eq!(some.next(), Some(Ok((2.0, 9.0))));
    assert_eq!((some.next(), some.next()), (None, None));
}

#[test]
fn the_memory_is_fixed() {
    assert!(size_of::<SwingingDoor>() <= 400);
}

#[test]
fn between_the_kept_ones() {
    let kept = [(1.0, 10.0), (3.0, 20.0), (4.0, 0.0)];
    let value = |time| interpolate(&kept, time);
    assert_eq!(
        [1.0, 2.0, 3.0, 3.25, 4.0].map(value),
        [10.0, 15.0, 20.0, 15.0, 0.0].map(Some)
    );
    assert_eq!([0.9, 4.1, f64::NAN].map(value), [None; 3]);
    assert_eq!(interpolate(&[], 1.0), None);
}

fn number() -> impl Strategy<Value = f64> {
    prop_oneof![
        -10.0..10.0,
        (-5..5_i32).prop_map(f64::from),
        (-1e150..1e150, -300..0).prop_map(|(number, power)| number * 10_f64.powi(power)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, failure_persistence: None, ..ProptestConfig::default() })]

    /// The main promise, with numbers of any size.
    #[test]
    fn no_reading_is_too_far(
        steps in prop::collection::vec((number(), number()), 0..100),
        tolerance in prop_oneof![0.01..5.0, number().prop_map(|n| n.abs().max(1e-300))],
        shift in number(),
    ) {
        let mut time = shift;
        let mut readings: Vec<Reading> = Vec::new();
        for (step, value) in steps {
            time += step.abs();
            if readings.last().is_none_or(|(last, _)| time > *last) && time.abs() < 1e150 {
                readings.push((time, value));
            }
        }
        check(&readings, &all(&readings, tolerance), tolerance);
    }

    /// Values that are as far as the tolerance or very near, where a rounding could be too
    /// much, with the smallest numbers and the largest.
    #[test]
    fn at_the_limit(
        values in prop::collection::vec((prop::sample::select(vec![-1.0, 0.0, 1.0]), -4..=4_i32), 2..60),
        (size, step) in prop::sample::select(vec![
            (1.0, 1.0), (0.1, 0.3), (1e6, 0.001), (1e-300, 1e10), (1e-290, 1e17), (1e100, 1e-200),
        ]),
        slope in -3..3_i32,
    ) {
        let readings: Vec<Reading> = values
            .iter()
            .enumerate()
            .map(|(i, (value, ulps))| {
                let value = value * (1.0 + f64::from(*ulps) * f64::EPSILON);
                (i as f64 * step, (value + f64::from(slope) * i as f64) * size)
            })
            .collect();
        check(&readings, &all(&readings, size), size);
    }

    /// Readings in lines, so that many are left out, and far from zero.
    #[test]
    fn lines_with_noise(
        pieces in prop::collection::vec((-3.0..3.0, 1..60_u8), 1..8),
        noise in prop::collection::vec(-1.0..1.0, 480),
        tolerance in prop_oneof![0.1..3.0, Just(1.0), 1e-9..1e-6],
        shift in prop::sample::select(vec![(0.0, 0.0), (1.7e9, 1e6), (-1e12, -1e9)]),
    ) {
        let mut value = shift.1;
        let mut readings = Vec::new();
        for (slope, count) in pieces {
            for _ in 0..count {
                value += slope;
                let time = shift.0 + readings.len() as f64;
                readings.push((time, value + noise[readings.len()]));
            }
        }
        check(&readings, &all(&readings, tolerance), tolerance);
    }
}
