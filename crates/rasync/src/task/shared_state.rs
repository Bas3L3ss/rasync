use std::{ sync::{ Arc, Mutex, atomic::{ AtomicU8, Ordering } }, task::{ Context, Poll, Waker } };

use crate::task::{ Status, Task };

pub struct SharedState<T> {
    inner: Mutex<InnerSharedState<T>>,
    pub status: Arc<AtomicU8>,
    join_waker: Arc<Mutex<Option<Waker>>>,
}

pub struct InnerSharedState<T> {
    value: Option<T>,
    task: Option<Arc<Task>>,
}

impl<T> SharedState<T> {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(InnerSharedState {
                value: None,
                task: None,
            }),
            join_waker: Arc::new(Mutex::new(None)),
            status: Arc::new(AtomicU8::new(Status::Running as u8)),
        }
    }

    pub fn complete(&self, value: T) {
        {
            let mut inner = self.inner.lock().unwrap();

            if self.status() != Status::Running {
                return;
            }

            inner.value = Some(value);
            self.set_status(Status::Finished);
        }

        self.wake_joiner();
    }

    pub fn take(&self) -> Option<T> {
        self.inner.lock().unwrap().value.take()
    }

    pub fn poll(&self, ctx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut inner = self.inner.lock().unwrap();
        let mut join_waker = self.join_waker.lock().unwrap();

        match self.status() {
            Status::Finished => Poll::Ready(inner.value.take()),

            Status::Cancelled | Status::Panicked => Poll::Ready(None),

            Status::Running | Status::CancelledRequested => {
                *join_waker = Some(ctx.waker().clone());
                Poll::Pending
            }
        }
    }

    pub fn wake_joiner(&self) {
        let waker = self.join_waker.lock().unwrap().take();

        if let Some(waker) = waker {
            waker.wake();
        }
    }

    pub fn status(&self) -> Status {
        Status::from_u8(self.status.load(Ordering::Acquire))
    }
    pub fn set_status(&self, status: Status) {
        self.status.store(status as u8, Ordering::Release);
    }

    pub fn set_panicked(&self) {
        {
            let mut inner = self.inner.lock().unwrap();

            match self.status() {
                Status::Running | Status::CancelledRequested => {
                    self.set_status(Status::Panicked);
                    inner.value = None;
                }

                _ => {
                    return;
                }
            }
        }

        self.wake_joiner();
    }

    pub fn cancel(&self) {
        let task = {
            let inner = self.inner.lock().unwrap();

            if self.status() != Status::Running {
                return;
            }

            self.set_status(Status::CancelledRequested);

            inner.task.as_ref().expect("Task not registered").clone()
        };

        task.schedule();
    }

    pub fn set_task(&self, task: Arc<Task>) {
        self.inner.lock().unwrap().task = Some(task.clone());
    }

    pub fn join_waker(&self) -> Arc<Mutex<Option<Waker>>> {
        self.join_waker.clone()
    }
}
