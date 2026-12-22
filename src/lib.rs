pub mod tests;
pub mod runtime;
use std::{ thread::{ self, JoinHandle }, time::Duration };

use crate::runtime::Runtime;

pub fn wait(sec: f64) {
    thread::sleep(Duration::from_secs_f64(sec));
}

pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
    where F: Future + Send + 'static, F::Output: Send + 'static
{
    unimplemented!()
}

pub fn block_on<F: Future + Send + 'static>(future: F) -> F::Output where F::Output: Send + 'static {
    let rt = Runtime::new();
    rt.block_on(future)
}
pub fn sleep() {
    unimplemented!()
}
pub fn yield_now<F: Future>() -> F::Output {
    unimplemented!()
}
