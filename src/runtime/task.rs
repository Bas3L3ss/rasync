use std::{
    pin::Pin,
    sync::{ Arc, Mutex, atomic::{ AtomicBool, Ordering }, mpsc::Sender },
    task::{ Context, Poll, Wake },
};

pub type TaskFuture = Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>;

pub struct State<T> {
    value: Mutex<Option<T>>,
}
impl<T: Send + 'static> State<T> {
    pub fn new() -> Self {
        Self { value: Mutex::new(None) }
    }
    pub fn set(&self, value: T) {
        *self.value.lock().unwrap() = Some(value);
    }

    pub fn take(&self) -> Option<T> {
        self.value.lock().unwrap().take()
    }
}

pub struct Task {
    future: TaskFuture,
    task_sender: Sender<Arc<Task>>,
    scheduled: AtomicBool,
}
impl Task {
    pub fn new<F, T>(future: F, tx: Sender<Arc<Task>>, state: Arc<State<T>>) -> Self
        where F: Future<Output = T> + Send + 'static, T: Send + 'static
    {
        let wrapped_future = async move {
            let output = future.await;
            state.set(output);
        };
        let future: TaskFuture = Mutex::new(Some(Box::pin(wrapped_future)));

        Self { future, task_sender: tx, scheduled: AtomicBool::new(false) }
    }

    pub fn set_scheduled(&self, val: bool) {
        self.scheduled.store(val, Ordering::Relaxed);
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
