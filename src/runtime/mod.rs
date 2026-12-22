mod runtime_waker;
use runtime_waker::*;

mod executor;
use executor::*;

mod task;

use std::{ sync::Arc, task::{ Context, Waker }, thread };

pub struct Runtime {
    executor: Executor,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            executor: Executor::new(),
        }
    }

    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        // 1. Pin the future
        let future = Box::pin(future);

        // 2. Create a Waker associated with the current thread
        let current_thread = thread::current();

        let waker = Waker::from(Arc::new(RunTimeWaker(current_thread)));

        // 3. Create Context using the Waker
        let mut context = Context::from_waker(&waker);

        // 4. Poll until completion
        self.executor.run(future, &mut context)
    }
}
