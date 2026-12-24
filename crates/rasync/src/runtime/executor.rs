use std::{ sync::{ Arc, Mutex, mpsc::{ Receiver, Sender } }, task::{ Context, Waker } };

use crate::{ task::{ SharedState, Task } };

pub struct Executor {
    task_queue: Mutex<Receiver<Arc<Task>>>,
}

impl Executor {
    pub fn new(rx: Receiver<Arc<Task>>) -> Self {
        Self { task_queue: Mutex::new(rx) }
    }

    pub fn run<F: Future + Send + 'static>(
        &self,
        future: F,
        task_sender: &Sender<Arc<Task>>
    ) -> F::Output
        where F::Output: Send + 'static
    {
        let state = Arc::new(SharedState::new());
        let executor_task = Arc::new(Task::new(future, task_sender.clone(), state.clone()));
        let _ = task_sender.send(executor_task);

        loop {
            if let Some(output) = state.take() {
                return output;
            }

            match self.task_queue.lock().unwrap().recv() {
                Ok(task) => {
                    let waker = Waker::from(task.clone());
                    let mut ctx = Context::from_waker(&waker);
                    task.set_scheduled(false);
                    task.poll(&mut ctx);
                }
                Err(_) => panic!("Task channel disconnected"),
            }
        }
    }
}
