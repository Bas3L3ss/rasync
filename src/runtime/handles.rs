use std::{ pin::Pin, sync::{ Arc, mpsc::Sender }, task::{ Context, Poll } };

use crate::runtime::{ task::{ SharedState, Task } };

pub struct JoinHandle<T> {
    state: Arc<SharedState<T>>,
}

impl<T> Future for JoinHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Self::Output> {
        self.state.poll(ctx)
    }
}

#[derive(Clone)]
pub struct RuntimeHandle {
    pub task_sender: Sender<Arc<Task>>,
}

impl RuntimeHandle {
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
        where F: Future + Send + 'static, F::Output: Send + 'static
    {
        let state = Arc::new(SharedState::new());

        let task = Arc::new(Task::new(future, self.task_sender.clone(), state.clone()));

        self.task_sender.send(task).expect("Task channel disconnected");

        JoinHandle { state }
    }
}
