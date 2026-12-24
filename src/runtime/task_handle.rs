use std::{ pin::Pin, sync::{ Arc }, task::{ Context, Poll } };

use crate::runtime::{ task::{ SharedState } };

pub struct TaskHandle<T> {
    pub state: Arc<SharedState<T>>,
}

impl<T> Future for TaskHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Self::Output> {
        self.state.poll(ctx)
    }
}
