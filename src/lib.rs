//! Keeps only the readings of a sensor that matter, with a maximum error that is never
//! exceeded.
//!
//! Most of the readings of a sensor are where a straight line between two others already
//! says. This crate leaves them out, one by one as they arrive and with fixed memory. If you
//! join the ones that it keeps with straight lines, no reading is farther from them than the
//! tolerance.
//!
//! ```
//! use swinging_door::SwingingDoor;
//!
//! let readings = [(0.0, 20.0), (1.0, 20.1), (2.0, 19.9), (3.0, 20.1), (4.0, 25.0), (5.0, 30.1)];
//!
//! let mut kept = Vec::new();
//! let mut door = SwingingDoor::new(0.5)?;
//! for (time, value) in readings {
//!     kept.extend(door.push(time, value)?);
//! }
//! kept.extend(door.finish());
//!
//! assert_eq!(kept, [(0.0, 20.0), (3.0, 20.1), (5.0, 30.1)]);
//! // What it says about one that was left out, which was 25.0.
//! let value = swinging_door::interpolate(&kept, 4.0).unwrap();
//! assert!((value - 25.0).abs() <= 0.5);
//! # Ok::<(), swinging_door::Error>(())
//! ```
//!
//! With all the readings at hand, [`compress`] does the same in one line.
//!
//! # What it promises
//!
//! - The error is never above the tolerance. That includes the errors of the floating-point
//!   numbers, both here and in [`interpolate`]. The
//!   [preprint](https://doi.org/10.5281/zenodo.25803199) proves it with two conditions: the
//!   tolerance is at least 2⁻¹⁰²², and no line lasts more than 2¹⁰²² times the time between
//!   its first two readings. No real sensor breaks them.
//! - What it keeps are readings, with their exact time and value. It does not invent any.
//! - The first and the last one are always kept.
//!
//! # Method
//!
//! Swinging door trending is from E. H. Bristol, U.S. patent 4,669,097, 1987, which has
//! expired. From the last kept reading, each new one leaves a range of slopes for the line,
//! like a door that closes, and when no slope is left, it keeps the reading before that one.
//! But the line to that reading can have a slope outside the range, so with the classic
//! algorithm the error can be almost twice the tolerance.
//!
//! This crate only keeps a reading if the slope of its own line is in the range, as in the
//! approximation of curves of J. Sklansky and V. Gonzalez, "Fast polygonal approximation of
//! digitized curves", Pattern Recognition 12(5), 1980,
//! <https://doi.org/10.1016/0031-3203(80)90031-X>. While there is a range left, it goes on
//! for up to 16 readings after the last one that could be kept, to see if there is a better
//! one.
#![no_std]

use core::fmt;
use core::iter::{Fuse, FusedIterator};

/// How many readings to look at after the last one that can be kept.
const RECENT: usize = 16;

/// Above this, a sum or a difference could be infinite.
const LARGEST: f64 = 1e150;

/// Decides which readings to keep, as they arrive.
#[derive(Debug, Clone)]
pub struct SwingingDoor {
    tolerance: f64,
    longest: f64,
    /// The last one that was kept.
    start: Option<(f64, f64)>,
    /// The last one that can be kept after it.
    end: Option<(f64, f64)>,
    /// The slopes from `start` that are near enough to all the readings after it.
    low: f64,
    high: f64,
    /// The readings after `end`, and how many of them have been looked at. It has room for
    /// one that has just arrived.
    recent: [(f64, f64); RECENT + 1],
    len: usize,
    seen: usize,
}

impl SwingingDoor {
    /// With the largest error that is allowed, in the unit of the values.
    ///
    /// # Errors
    ///
    /// [`Error::Tolerance`] if it is not a positive number.
    pub fn new(tolerance: f64) -> Result<Self, Error> {
        if !(tolerance > 0.0 && tolerance < LARGEST) {
            return Err(Error::Tolerance);
        }
        Ok(Self {
            tolerance,
            longest: f64::INFINITY,
            start: None,
            end: None,
            low: f64::NEG_INFINITY,
            high: f64::INFINITY,
            recent: [(0.0, 0.0); RECENT + 1],
            len: 0,
            seen: 0,
        })
    }

    /// Keeps a reading at least each `time`, if there are any, although nothing changes.
    ///
    /// Without it, a value that is always the same gives nothing until the end.
    #[must_use]
    pub fn at_least_each(mut self, time: f64) -> Self {
        self.longest = time;
        self
    }

    /// Adds a reading. Returns one that has to be kept, if it is already known: this one or
    /// a previous one.
    ///
    /// # Errors
    ///
    /// [`Error::Number`] if it is infinite, `NaN` or above 1e150, and [`Error::Time`] if it
    /// is not later than the previous one. The reading is ignored, and you can go on with the
    /// next one.
    pub fn push(&mut self, time: f64, value: f64) -> Result<Option<(f64, f64)>, Error> {
        if !(time.abs() < LARGEST && value.abs() < LARGEST) {
            return Err(Error::Number);
        }
        let recent = self.recent[..self.len].last().copied();
        if recent
            .or(self.end)
            .or(self.start)
            .is_some_and(|(last, _)| time <= last)
        {
            return Err(Error::Time);
        }
        if self.start.is_none() {
            self.start = Some((time, value));
            return Ok(self.start);
        }
        self.recent[self.len] = (time, value);
        self.len += 1;
        Ok(self.advance())
    }

    /// The rest of the readings that have to be kept. The last one is always among them.
    #[must_use]
    pub fn finish(self) -> Rest {
        Rest(self)
    }

    /// Looks at the recent readings until there is one to keep.
    fn advance(&mut self) -> Option<(f64, f64)> {
        let (start_time, start_value) = self.start?;
        while self.seen < self.len {
            let (time, value) = self.recent[self.seen];
            let elapsed = time - start_time;
            if self.end.is_some() && elapsed > self.longest {
                return self.close();
            }
            let slope = (value - start_value) / elapsed;
            self.seen += 1;
            if self.end.is_none() || slope.is_finite() && self.low <= slope && slope <= self.high {
                self.end = Some((time, value));
                self.recent.copy_within(self.seen..self.len, 0);
                self.len -= self.seen;
                self.seen = 0;
            }
            // The roundings here and in `interpolate` add up to less than this. The last term
            // is for the slopes that are too small to be exact.
            let error = 8.0 * f64::EPSILON * (value.abs() + start_value.abs() + self.tolerance)
                + elapsed * f64::MIN_POSITIVE;
            let room = self.tolerance - error;
            self.low = self.low.max((value - room - start_value) / elapsed);
            self.high = self.high.min((value + room - start_value) / elapsed);
            if self.low > self.high || self.seen == RECENT {
                return self.close();
            }
        }
        None
    }

    /// Keeps the last one that can be kept, and starts again from it.
    fn close(&mut self) -> Option<(f64, f64)> {
        self.start = self.end.take();
        self.low = f64::NEG_INFINITY;
        self.high = f64::INFINITY;
        self.seen = 0;
        self.start
    }
}

/// The last readings to keep, returned by [`SwingingDoor::finish`].
#[derive(Debug, Clone)]
pub struct Rest(SwingingDoor);

impl Iterator for Rest {
    type Item = (f64, f64);

    fn next(&mut self) -> Option<(f64, f64)> {
        self.0.advance().or_else(|| {
            self.0.end?;
            self.0.close()
        })
    }
}

impl FusedIterator for Rest {}

/// Gives only the readings that have to be kept.
///
/// ```
/// let readings = (0..1000).map(|time| f64::from(time)).map(|time| (time, (time / 100.0).sin()));
///
/// let kept = swinging_door::compress(readings, 0.01)?.collect::<Result<Vec<_>, _>>()?;
///
/// assert_eq!(kept.len(), 27);
/// # Ok::<(), swinging_door::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::Tolerance`] if the tolerance is not a positive number. If a reading is not valid,
/// as [`SwingingDoor::push`] explains, the iterator gives its error in its place.
pub fn compress<I>(readings: I, tolerance: f64) -> Result<Compress<I::IntoIter>, Error>
where
    I: IntoIterator<Item = (f64, f64)>,
{
    Ok(Compress {
        readings: readings.into_iter().fuse(),
        rest: SwingingDoor::new(tolerance)?.finish(),
    })
}

/// The readings to keep, returned by [`compress`].
#[derive(Debug, Clone)]
pub struct Compress<I> {
    readings: Fuse<I>,
    rest: Rest,
}

impl<I: Iterator<Item = (f64, f64)>> Iterator for Compress<I> {
    type Item = Result<(f64, f64), Error>;

    fn next(&mut self) -> Option<Self::Item> {
        for (time, value) in self.readings.by_ref() {
            if let Some(result) = self.rest.0.push(time, value).transpose() {
                return Some(result);
            }
        }
        self.rest.next().map(Ok)
    }
}

impl<I: Iterator<Item = (f64, f64)>> FusedIterator for Compress<I> {}

/// The value at any time, on the straight line between the two nearest readings.
///
/// The readings have to be in order. Before the first one and after the last one, it is
/// `None`.
#[must_use]
pub fn interpolate(kept: &[(f64, f64)], time: f64) -> Option<f64> {
    let place = kept.partition_point(|(other, _)| *other < time);
    let (after, end) = *kept.get(place)?;
    if after <= time {
        // It is the same time.
        return Some(end);
    }
    let (before, start) = *kept.get(place.checked_sub(1)?)?;
    Some(start + (end - start) * ((time - before) / (after - before)))
}

/// Why a tolerance or a reading is not valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The tolerance is not a positive number.
    Tolerance,
    /// The time or the value is infinite, `NaN` or above 1e150.
    Number,
    /// The time is not later than the previous one.
    Time,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Tolerance => "the tolerance must be a positive number",
            Self::Number => "the time and the value must be finite numbers, up to 1e150",
            Self::Time => "each time must be later than the previous one",
        })
    }
}

impl core::error::Error for Error {}
