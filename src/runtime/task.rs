use std::{
    pin::Pin,
    sync::{ Arc, Mutex, atomic::{ AtomicBool, Ordering }, mpsc::Sender },
    task::{ Context, Poll, Wake },
};

type TaskFuture = Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>;

pub struct Task {
    future: TaskFuture,
    task_sender: Sender<Arc<Task>>,
    scheduled: AtomicBool,
}
impl Task {
    pub fn new<F>(future: F, tx: Sender<Arc<Task>>) -> Self
        where F: Future<Output = ()> + Send + 'static
    {
        let future: TaskFuture = Mutex::new(Some(Box::pin(future)));

        Self { future, task_sender: tx, scheduled: AtomicBool::new(false) }
    }

    pub fn poll(&self, ctx: &mut Context<'_>) {
        let mut future = if let Some(future) = self.future.lock().unwrap().take() {
            future
        } else {
            return;
        };

        match future.as_mut().poll(ctx) {
            Poll::Ready(()) => {}
            Poll::Pending => {
                *self.future.lock().unwrap() = Some(future);
            }
        }
    }
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        if !self.scheduled.swap(true, Ordering::Relaxed) {
            let tx = self.task_sender.clone();
            let _ = tx.send(self);
        }
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if !self.scheduled.swap(true, Ordering::Relaxed) {
            let _ = self.task_sender.send(self.clone());
        }
    }
}
