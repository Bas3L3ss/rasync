pub mod tests;
pub mod runtime;
use std::{ thread::{ self }, time::Duration };

pub fn wait(sec: f64) {
    thread::sleep(Duration::from_secs_f64(sec));
}
