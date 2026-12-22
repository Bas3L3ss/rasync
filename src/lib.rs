pub mod tests;
use std::{ thread::{ self, JoinHandle }, time::Duration };

pub fn wait(sec: f64) {
    thread::sleep(Duration::from_secs_f64(sec));
}

pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
    where F: Future + Send + 'static, F::Output: Send + 'static
{
    unimplemented!()
}
pub fn block_on<F: Future>(future: F) -> F::Output {
    // let rt = Runtime::new().unwrap();
    // rt.block_on(future);
    unimplemented!()
}
pub fn sleep() {
    unimplemented!()
}
pub fn yield_now<F: Future>() -> F::Output {
    unimplemented!()
}
