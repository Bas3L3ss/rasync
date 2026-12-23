mod executor;
use executor::*;

mod task;

pub mod sleep;
pub use sleep::*;

pub mod yield_now;
use uuid::Uuid;
pub use yield_now::*;

pub mod handles;
pub use handles::*;

pub mod timer;
pub use timer::*;

use std::{
    sync::{ Arc, atomic::{ AtomicBool, Ordering }, mpsc::{ Sender, channel } },
    thread,
    time::{ Duration, Instant },
};

use crate::runtime::task::Task;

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
    pub fn handle(&self) -> RuntimeHandle {
        RuntimeHandle {
            task_sender: self.task_sender.clone(),
        }
    }

    pub fn timer(&self) -> Arc<Timer> {
        self.timer.clone()
    }

    pub fn block_on<F: Future + Send + 'static>(self, future: F) -> F::Output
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

    pub fn sleep(&self, duration: Duration) -> Sleep {
        sleep(duration, self.timer.clone())
    }
}
