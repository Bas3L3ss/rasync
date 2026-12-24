use std::{ pin::Pin, sync::{ Arc }, task::{ Context, Poll } };

use crate::task::{ SharedState, Status, Task };

pub struct TaskHandle<T> {
    pub state: Arc<SharedState<T>>,
}

impl<T> Future for TaskHandle<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Self::Output> {
        self.state.poll(ctx)
    }
}

impl<T> TaskHandle<T> {
    pub fn new(state: Arc<SharedState<T>>) -> Self {
        Self { state }
    }

    pub fn set_task(&self, task: Arc<Task>) {
        self.state.set_task(task);
    }

    pub fn cancel(&self) {
        self.state.cancel();
    }
    pub fn is_cancelled(&self) -> bool {
        self.state.status() == Status::Cancelled
    }
    pub fn is_cancelled_requested(&self) -> bool {
        self.state.status() == Status::CancelledRequested
    }
    pub fn is_running(&self) -> bool {
        self.state.status() == Status::Running
    }
    pub fn is_finished(&self) -> bool {
        self.state.status() == Status::Finished
    }
    pub fn is_panicked(&self) -> bool {
        self.state.status() == Status::Panicked
    }
}
