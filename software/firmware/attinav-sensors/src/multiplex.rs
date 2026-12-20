//! Time-multiplexed acquisition of several RM3100 triads.
//!
//! An RM3100 drives its coils while it measures, and a neighbouring triad picks that field up. The
//! board is also only magnetically quiet when nothing toggles on it. Both rules (hardware README,
//! magnetic hygiene rules 5 and 8) come down to one sequence, which [`measure_round`] owns:
//!
//! ```text
//! for each triad:  hook → start → wait for data-ready → read
//!                  └ bus traffic allowed ┘ └── silence ──┘ └ bus traffic allowed
//! ```
//!
//! Exactly one triad integrates at a time, and between its start command and its data-ready edge
//! this module issues no bus transaction at all. Whatever else needs a bus during an acquisition
//! (the accelerometers, the motion gate) goes into the hook, which runs to completion before the
//! next start command is sent.

use embedded_hal_async::spi::SpiDevice;

use crate::Error;
use crate::rm3100::{self, Measurement, Rm3100};

/// Data-ready line of one triad.
pub trait DataReady {
    /// Waits until the line is high. Returns `false` when that did not happen within the
    /// implementation's time limit (a dead or unpowered triad must not stall the round).
    fn wait_ready(&mut self) -> impl Future<Output = bool>;
}

/// Why a triad delivered no measurement in a round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fault<E> {
    /// The start command failed on the bus.
    Start(Error<E>),
    /// Data-ready did not rise in time.
    Timeout,
    /// Reading the result failed on the bus.
    Read(Error<E>),
}

/// Measures the `active` triads one after the other and returns one entry per triad: `None` when
/// it was not asked for, otherwise its measurement or the reason there is none.
///
/// `before(k)` is awaited ahead of triad `k`'s start command; it is the only place where other bus
/// traffic may happen during the round. A triad that fails does not stop the round.
pub async fn measure_round<SPI: SpiDevice, R: DataReady, const N: usize>(
    devs: &mut [Rm3100<SPI>; N],
    ready: &mut [R; N],
    active: [bool; N],
    mut before: impl AsyncFnMut(usize),
) -> [Option<Result<Measurement, Fault<SPI::Error>>>; N] {
    let mut out = core::array::from_fn(|_| None);
    for k in 0..N {
        if !active[k] {
            continue;
        }
        before(k).await;
        out[k] = Some(measure_one(&mut devs[k], &mut ready[k]).await);
    }
    out
}

/// Start, silent wait, read.
async fn measure_one<SPI: SpiDevice, R: DataReady>(
    dev: &mut Rm3100<SPI>,
    ready: &mut R,
) -> Result<Measurement, Fault<SPI::Error>> {
    dev.start_single().await.map_err(Fault::Start)?;
    if !ready.wait_ready().await {
        return Err(Fault::Timeout);
    }
    dev.read_measurement().await.map_err(Fault::Read)
}

/// Approximate maximum rate of complete rounds over `triads` multiplexed triads, Hz: the
/// three-axis rate of one triad divided by the number of triads taking turns.
#[must_use]
pub fn max_round_rate_hz(cycle_count: u16, triads: usize) -> f32 {
    rm3100::max_sample_rate_hz(cycle_count) / triads.max(1) as f32
}

#[cfg(test)]
mod tests {
    use core::future::ready;
    use std::sync::{Arc, Mutex};

    use embedded_hal::spi::ErrorKind;
    use embedded_hal_async::spi::{ErrorType, Operation};

    use super::*;
    use crate::rm3100::{POLL_XYZ, reg};

    /// Everything that can happen on the board during a round, in the order it happened.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Ev {
        /// The hook ran ahead of triad `k`.
        Hook(usize),
        /// Start command written to triad `k`.
        Start(usize),
        /// Data-ready of triad `k` awaited.
        Wait(usize),
        /// Result read from triad `k`.
        Read(usize),
    }

    /// Event log shared by the mocks of one test.
    #[derive(Clone, Default)]
    struct Log(Arc<Mutex<Vec<Ev>>>);

    impl Log {
        fn push(&self, ev: Ev) {
            self.0.lock().unwrap().push(ev);
        }

        fn events(&self) -> Vec<Ev> {
            self.0.lock().unwrap().clone()
        }
    }

    /// One triad's bus device, recording its transactions in the shared log.
    struct Bus {
        k: usize,
        log: Log,
        fail_start: bool,
        fail_read: bool,
    }

    impl ErrorType for Bus {
        type Error = ErrorKind;
    }

    impl SpiDevice for Bus {
        fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> impl Future<Output = Result<(), ErrorKind>> {
            ready(self.run(operations))
        }
    }

    impl Bus {
        fn run(&self, operations: &mut [Operation<'_, u8>]) -> Result<(), ErrorKind> {
            for op in operations {
                match op {
                    Operation::Write(w) => {
                        assert_eq!(*w, [reg::POLL, POLL_XYZ]);
                        self.log.push(Ev::Start(self.k));
                        if self.fail_start {
                            return Err(ErrorKind::Other);
                        }
                    }
                    Operation::Transfer(r, w) => {
                        assert_eq!(w[0], 0x80 | reg::MX);
                        self.log.push(Ev::Read(self.k));
                        if self.fail_read {
                            return Err(ErrorKind::Other);
                        }
                        // X = k + 1, Y = -1, Z = 0.
                        r.copy_from_slice(&[0, 0, 0, self.k as u8 + 1, 0xFF, 0xFF, 0xFF, 0, 0, 0]);
                    }
                    _ => panic!("unexpected bus operation"),
                }
            }
            Ok(())
        }
    }

    /// One triad's data-ready line.
    struct Line {
        k: usize,
        log: Log,
        rises: bool,
    }

    impl DataReady for Line {
        fn wait_ready(&mut self) -> impl Future<Output = bool> {
            self.log.push(Ev::Wait(self.k));
            ready(self.rises)
        }
    }

    fn board(log: &Log) -> ([Rm3100<Bus>; 3], [Line; 3]) {
        (
            core::array::from_fn(|k| {
                Rm3100::new(Bus {
                    k,
                    log: log.clone(),
                    fail_start: false,
                    fail_read: false,
                })
            }),
            core::array::from_fn(|k| Line {
                k,
                log: log.clone(),
                rises: true,
            }),
        )
    }

    fn value(k: i32) -> Measurement {
        Measurement { x: k + 1, y: -1, z: 0 }
    }

    #[tokio::test]
    async fn one_triad_at_a_time_and_silence_while_it_integrates() {
        let log = Log::default();
        let (mut devs, mut lines) = board(&log);
        let out = measure_round(&mut devs, &mut lines, [true; 3], async |k| {
            log.push(Ev::Hook(k));
        })
        .await;
        assert_eq!(out, [Some(Ok(value(0))), Some(Ok(value(1))), Some(Ok(value(2)))]);
        // The hook (all other bus traffic) and the previous triad's read are over before a start
        // command goes out, and nothing sits between a start and its data-ready wait.
        #[rustfmt::skip]
        assert_eq!(log.events(), [
            Ev::Hook(0), Ev::Start(0), Ev::Wait(0), Ev::Read(0),
            Ev::Hook(1), Ev::Start(1), Ev::Wait(1), Ev::Read(1),
            Ev::Hook(2), Ev::Start(2), Ev::Wait(2), Ev::Read(2),
        ]);
    }

    #[tokio::test]
    async fn inactive_triads_are_left_alone() {
        let log = Log::default();
        let (mut devs, mut lines) = board(&log);
        let out = measure_round(&mut devs, &mut lines, [false, true, false], async |k| {
            log.push(Ev::Hook(k));
        })
        .await;
        assert_eq!(out, [None, Some(Ok(value(1))), None]);
        assert_eq!(log.events(), [Ev::Hook(1), Ev::Start(1), Ev::Wait(1), Ev::Read(1)]);
    }

    #[tokio::test]
    async fn a_failing_triad_does_not_stop_the_round() {
        let log = Log::default();
        let (mut devs, mut lines) = board(&log);
        lines[0].rises = false;
        devs[1] = Rm3100::new(Bus {
            k: 1,
            log: log.clone(),
            fail_start: true,
            fail_read: false,
        });
        let out = measure_round(&mut devs, &mut lines, [true; 3], async |_| {}).await;
        assert_eq!(
            out,
            [
                Some(Err(Fault::Timeout)),
                Some(Err(Fault::Start(Error::Spi(ErrorKind::Other)))),
                Some(Ok(value(2))),
            ]
        );
        // No result is read from a triad that timed out, none is awaited from one that never started.
        assert_eq!(
            log.events(),
            [
                Ev::Start(0),
                Ev::Wait(0),
                Ev::Start(1),
                Ev::Start(2),
                Ev::Wait(2),
                Ev::Read(2)
            ]
        );

        let log = Log::default();
        let (mut devs, mut lines) = board(&log);
        devs[2] = Rm3100::new(Bus {
            k: 2,
            log: log.clone(),
            fail_start: false,
            fail_read: true,
        });
        let out = measure_round(&mut devs, &mut lines, [false, false, true], async |_| {}).await;
        assert_eq!(out[2], Some(Err(Fault::Read(Error::Spi(ErrorKind::Other)))));
    }

    #[test]
    fn round_rate_divides_by_the_triads_taking_turns() {
        let one = rm3100::max_sample_rate_hz(400);
        assert!((max_round_rate_hz(400, 3) - one / 3.0).abs() < 1e-3);
        assert!((max_round_rate_hz(400, 1) - one).abs() < 1e-3);
        assert!((max_round_rate_hz(400, 0) - one).abs() < 1e-3);
    }
}
