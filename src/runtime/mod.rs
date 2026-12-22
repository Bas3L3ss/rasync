mod runtime_waker;
use runtime_waker::*;

mod executor;
use executor::*;

use std::{ sync::Arc, task::{ Context, Poll, Waker }, thread };

pub struct Runtime {}

impl Runtime {
    pub fn new() -> Self {
        Self {}
    }

    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        // 1. Pin the future
        let mut future = Box::pin(future);

        // 2. Create a Waker associated with the current thread
        let current_thread = thread::current();

        let waker = Waker::from(Arc::new(RunTimeWaker(current_thread)));

        // 3. Create Context using the Waker
        let mut context = Context::from_waker(&waker);

        // 4. Poll until completion
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => {
                    return output;
                }

                Poll::Pending => {
                    thread::park();
                }
            }
        }
    }
}
