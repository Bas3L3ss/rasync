pub mod runtime;
pub use rasync_macros::{ rasync, block_on, spawn, sleep, yield_now };

use std::{ thread::{ self }, time::Duration };

pub fn wait(d: Duration) {
    thread::sleep(d);
}
