mod executor;
use executor::*;

pub mod yield_now;
pub use yield_now::*;

pub mod rt_handle;
pub use rt_handle::*;

use std::{ sync::{ Arc, mpsc::{ Sender, channel } }, thread };

use crate::{ task::Task, timer::Timer };

pub struct Runtime {
    executor: Executor,
    timer: Arc<Timer>,
    task_sender: Sender<Arc<Task>>,
}

impl Runtime {
    pub fn new() -> Self {
        let (tx, rx) = channel();

        Self {
            executor: Executor::new(rx),
            task_sender: tx,
            timer: Arc::new(Timer::new()),
        }
    }

    pub fn block_on<F: Future + Send + 'static>(&self, future: F) -> F::Output
        where F::Output: Send + 'static
    {
        let timer_cloned = self.timer.clone();

        let handle = thread::spawn(move || {
            timer_cloned.wake_expired();
        });

        let out = self.executor.run(future, &self.task_sender);

        self.timer.shutdown();

        handle.join().unwrap();

        out
    }

    pub fn handle(&self) -> RuntimeHandle {
        RuntimeHandle::new(self.task_sender.clone(), self.timer.clone())
    }
}
