mod executor;
use executor::*;

mod task;

use std::{ sync::{ Arc, mpsc::{ Sender, channel } } };

use crate::runtime::task::Task;

pub struct Runtime {
    executor: Executor,
    task_sender: Sender<Arc<Task>>,
}

impl Runtime {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            executor: Executor::new(rx),
            task_sender: tx,
        }
    }

    pub fn block_on<F: Future + Send + 'static>(&self, future: F) -> F::Output
        where F::Output: Send + 'static
    {
        self.executor.run(future, &self.task_sender)
    }
}
