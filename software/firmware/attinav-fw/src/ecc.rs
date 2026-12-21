//! Flash ECC fault handling.
//!
//! The STM32U5 flash is ECC-protected per quad-word. A read of a quad-word whose programming was
//! interrupted (reset or power loss mid-write) does not return a bus error: the garbage data is
//! delivered *and* a non-maskable interrupt fires with `ECCD` set. Without a handler the NMI ends
//! in the default handler and the MCU would reset on every boot that reads the torn slot.
//!
//! The handler here clears the flag and records the fault; code that reads flash it did not write
//! itself (the state store, the staged-image verification) calls [`take_fault`] around the read
//! and treats the data as invalid when a fault happened.
//!
//! A *corrected* single error sets `ECCC` and raises nothing here (`ECCIE` is off), and while
//! `ECCC` stays set the flash no longer reports double errors at all: "When the ECCC flag is set,
//! a further two-errors detection is not able to generate the NMI" and `ECCD` is only set "if
//! ECCC and ECCD were previously cleared" (RM0456 Rev 7, flash ECC section and `FLASH_ECCR`).
//! [`take_fault`] therefore also clears `ECCC`, so that every guarded read starts with the
//! detection armed. A corrected error in the middle of a guarded read can still hide a double
//! error later in the same read; the record and image CRCs are what catches that case.

use core::sync::atomic::{AtomicBool, Ordering};

use cortex_m_rt::exception;
use embassy_stm32::pac;

static FAULT: AtomicBool = AtomicBool::new(false);

#[exception]
unsafe fn NonMaskableInt() {
    let eccr = pac::FLASH.eccr().read();
    if eccr.eccd() || eccr.eccc() {
        // Both flags are "write 1 to clear"; the NMI line stays asserted until ECCD is cleared.
        pac::FLASH.eccr().write(|w| {
            w.set_eccd(true);
            w.set_eccc(true);
        });
        FAULT.store(true, Ordering::SeqCst);
    }
    // No other NMI source is enabled (no clock security system, no SRAM parity).
}

/// Returns `true` when an uncorrectable ECC fault happened since the previous call, and forgets
/// it. Also clears a pending corrected-error flag, which would otherwise mask the next fault.
pub fn take_fault() -> bool {
    if pac::FLASH.eccr().read().eccc() {
        // Write-one-to-clear; the zeros written to the other bits leave `ECCD` alone and keep the
        // correction interrupt disabled, as it is after reset.
        pac::FLASH.eccr().write(|w| w.set_eccc(true));
    }
    FAULT.swap(false, Ordering::SeqCst)
}
