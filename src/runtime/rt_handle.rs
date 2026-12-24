use std::{ sync::{ Arc, mpsc::Sender }, time::Duration };

use crate::runtime::{ Sleep, TaskHandle, Timer, YieldNow, sleep, task::{ SharedState, Task } };

#[derive(Clone)]
pub struct RuntimeHandle {
    pub task_sender: Sender<Arc<Task>>,
    pub timer: Arc<Timer>,
}

impl RuntimeHandle {
    pub fn new(task_sender: Sender<Arc<Task>>, timer: Arc<Timer>) -> Self {
        Self { task_sender, timer }
    }
    pub fn spawn<F>(&self, future: F) -> TaskHandle<F::Output>
        where F: Future + Send + 'static, F::Output: Send + 'static
    {
        let state = Arc::new(SharedState::new());

        let task = Arc::new(Task::new(future, self.task_sender.clone(), state.clone()));

        self.task_sender.send(task).expect("Task channel disconnected");

        TaskHandle { state }
    }

    pub fn sleep(&self, duration: Duration) -> Sleep {
        Sleep::new(self.timer.clone(), duration)
    }

    pub fn yield_now(&self) -> YieldNow {
        YieldNow { yielded: false }
    }
}
