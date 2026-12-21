//! Running statistics for shot averaging.

use crate::math::Vec3;

/// Welford running mean and variance of a stream of 3-vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Accumulator3 {
    n: u32,
    mean: Vec3,
    m2: Vec3,
}

impl Accumulator3 {
    /// Empty accumulator.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            n: 0,
            mean: Vec3::ZERO,
            m2: Vec3::ZERO,
        }
    }

    /// Adds one sample.
    pub fn push(&mut self, v: Vec3) {
        self.n += 1;
        let n = f64::from(self.n);
        let delta = v - self.mean;
        self.mean = self.mean + delta * (1.0 / n);
        let delta2 = v - self.mean;
        self.m2 = Vec3::new(
            self.m2.x + delta.x * delta2.x,
            self.m2.y + delta.y * delta2.y,
            self.m2.z + delta.z * delta2.z,
        );
    }

    /// Number of samples.
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.n
    }

    /// Mean (zero when empty).
    #[must_use]
    pub const fn mean(&self) -> Vec3 {
        self.mean
    }

    /// Per-axis sample standard deviation (zero with fewer than two samples).
    #[must_use]
    pub fn std_dev(&self) -> Vec3 {
        if self.n < 2 {
            return Vec3::ZERO;
        }
        let d = f64::from(self.n - 1);
        Vec3::new(
            libm::sqrt(self.m2.x / d),
            libm::sqrt(self.m2.y / d),
            libm::sqrt(self.m2.z / d),
        )
    }

    /// Standard error of the mean (per axis).
    #[must_use]
    pub fn std_err(&self) -> Vec3 {
        if self.n == 0 {
            return Vec3::ZERO;
        }
        self.std_dev() * (1.0 / libm::sqrt(f64::from(self.n)))
    }

    /// Frozen summary.
    #[must_use]
    pub fn summary(&self) -> SampleStats {
        SampleStats {
            count: self.n,
            mean: self.mean,
            std_dev: self.std_dev(),
        }
    }
}

/// Largest excursion of a stream of 3-vectors from its own mean, in one pass and without storage.
///
/// This is the motion gate's measure. A MEMS gyro at rest does not read zero: the ICM-42688-P has
/// a zero-rate output of up to ±0.5 °/s per axis (TDK DS-000347 Rev 1.6, Table 1), as large as the
/// motion threshold itself, so the raw rate magnitude cannot be compared with it. The offset is
/// constant over a shot; what moves the instrument is what departs from the window mean.
///
/// Per axis the largest departure from the mean is exactly `max(max − mean, mean − min)`. The
/// value returned is the norm of those three per-axis figures, which need not come from the same
/// sample: it is never below the true peak magnitude and at most √3 above it.
///
/// A rotation at a constant rate over the whole window is part of the mean and is **not** seen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PeakDeviation3 {
    acc: Accumulator3,
    min: Vec3,
    max: Vec3,
}

impl PeakDeviation3 {
    /// Empty tracker.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            acc: Accumulator3::new(),
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        }
    }

    /// Adds one sample.
    pub fn push(&mut self, v: Vec3) {
        if self.acc.count() == 0 {
            self.min = v;
            self.max = v;
        } else {
            self.min = Vec3::new(self.min.x.min(v.x), self.min.y.min(v.y), self.min.z.min(v.z));
            self.max = Vec3::new(self.max.x.max(v.x), self.max.y.max(v.y), self.max.z.max(v.z));
        }
        self.acc.push(v);
    }

    /// Number of samples.
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.acc.count()
    }

    /// Mean of the samples (the offset that was removed; zero when empty).
    #[must_use]
    pub const fn mean(&self) -> Vec3 {
        self.acc.mean()
    }

    /// Peak deviation from the mean; `None` with fewer than two samples.
    ///
    /// One sample is its own mean and would always read as zero, that is as "no motion": a sensor
    /// that answered once and then failed must not pass for a still instrument.
    #[must_use]
    pub fn peak(&self) -> Option<f64> {
        if self.acc.count() < 2 {
            return None;
        }
        let m = self.acc.mean();
        let up = self.max - m;
        let down = m - self.min;
        Some(Vec3::new(up.x.max(down.x), up.y.max(down.y), up.z.max(down.z)).norm())
    }
}

/// Summary of one sensor over one shot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SampleStats {
    /// Number of samples averaged.
    pub count: u32,
    /// Mean, in raw sensor counts.
    pub mean: Vec3,
    /// Sample standard deviation per axis, in raw sensor counts.
    pub std_dev: Vec3,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_and_variance() {
        let mut a = Accumulator3::new();
        for i in 0..5 {
            let v = f64::from(i);
            a.push(Vec3::new(v, 2.0 * v, -v));
        }
        assert_eq!(a.count(), 5);
        assert!((a.mean().x - 2.0).abs() < 1e-12);
        assert!((a.mean().y - 4.0).abs() < 1e-12);
        // Sample variance of 0..4 is 2.5.
        assert!((a.std_dev().x - 2.5f64.sqrt()).abs() < 1e-12);
        assert!((a.std_dev().y - (4.0 * 2.5f64).sqrt()).abs() < 1e-12);
        assert!((a.std_err().x - (2.5f64 / 5.0).sqrt()).abs() < 1e-12);
    }

    #[test]
    fn empty_is_safe() {
        let a = Accumulator3::new();
        assert_eq!(a.std_dev(), Vec3::ZERO);
        assert_eq!(a.std_err(), Vec3::ZERO);
        assert_eq!(a.summary().count, 0);
    }

    #[test]
    fn peak_deviation_ignores_a_constant_offset() {
        // A gyro at rest with 0.3 °/s of zero-rate output on every axis: 0.52 °/s of raw
        // magnitude, above the 0.5 °/s default threshold, and no motion at all.
        let mut p = PeakDeviation3::new();
        assert_eq!(p.peak(), None);
        for i in 0..100 {
            let n = if i % 2 == 0 { 0.01 } else { -0.01 };
            p.push(Vec3::new(0.3 + n, 0.3 - n, 0.3 + n));
        }
        assert_eq!(p.count(), 100);
        assert!((p.mean().x - 0.3).abs() < 1e-12);
        let peak = p.peak().unwrap();
        assert!((peak - 0.01 * 3f64.sqrt()).abs() < 1e-9, "{peak}");
    }

    #[test]
    fn peak_deviation_sees_a_transient() {
        let offset = Vec3::new(0.3, -0.4, 0.2);
        let mut p = PeakDeviation3::new();
        for i in 0..100 {
            let bump = if i == 40 { Vec3::new(0.0, 2.0, 0.0) } else { Vec3::ZERO };
            p.push(offset + bump);
        }
        // Mean of y is offset + 2/100; the bump sample stands 2 − 0.02 above it.
        assert!((p.peak().unwrap() - 1.98).abs() < 1e-9);
        // Bounds: never below the true peak magnitude, at most √3 above it.
        let mut q = PeakDeviation3::new();
        q.push(Vec3::new(1.0, 0.0, 0.0));
        q.push(Vec3::new(0.0, 1.0, 0.0));
        q.push(Vec3::new(0.0, 0.0, 1.0));
        let truth = (Vec3::new(1.0, 0.0, 0.0) - q.mean()).norm();
        let got = q.peak().unwrap();
        assert!(got >= truth && got <= truth * 3f64.sqrt() + 1e-12);
    }

    #[test]
    fn peak_deviation_of_one_sample_is_unknown() {
        let mut p = PeakDeviation3::new();
        p.push(Vec3::new(5.0, -3.0, 1.0));
        assert_eq!(p.peak(), None);
        p.push(Vec3::new(5.0, -3.0, 1.0));
        assert_eq!(p.peak(), Some(0.0));
    }
}
