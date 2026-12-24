pub mod runtime;
pub use rasync_macros::main;

use std::{ thread::{ self }, time::Duration };

pub fn wait(d: Duration) {
    thread::sleep(d);
}
