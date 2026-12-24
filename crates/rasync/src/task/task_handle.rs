use std::{ pin::Pin, sync::{ Arc }, task::{ Context, Poll } };

use crate::task::SharedState;

pub struct TaskHandle<T> {
    pub state: Arc<SharedState<T>>,
}

impl<T> Future for TaskHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Self::Output> {
        self.state.poll(ctx)
    }
}

impl<T> TaskHandle<T> {
    pub fn cancel(self) {}
    pub fn is_cancelled(&self) -> bool {
        false
    }
    pub fn is_finished(&self) -> bool {
        true
    }
}
