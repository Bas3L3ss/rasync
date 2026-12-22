use std::{ sync::{ Arc, mpsc::{ Receiver, Sender } }, task::{ Context, Waker } };

use crate::runtime::task::{ State, Task };

pub struct Executor {
    task_queue: Receiver<Arc<Task>>,
}

impl Executor {
    pub fn new(rx: Receiver<Arc<Task>>) -> Self {
        Self { task_queue: rx }
    }

    pub fn run<F: Future + Send + 'static>(
        &self,
        future: F,
        task_sender: &Sender<Arc<Task>>
    ) -> F::Output
        where F::Output: Send + 'static
    {
        let future: F = future;
        let state = Arc::new(State::new());
        let _ = task_sender.send(Arc::new(Task::new(future, task_sender.clone(), state.clone())));

        loop {
            if let Some(out) = state.take() {
                return out;
            }

            match self.task_queue.recv() {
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
