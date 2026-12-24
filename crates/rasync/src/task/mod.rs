pub mod task_handle;
pub use task_handle::*;

pub mod shared_state;
pub use shared_state::*;

pub mod status;
pub use status::*;

use std::{
    panic::{ AssertUnwindSafe, catch_unwind },
    pin::Pin,
    sync::{ Arc, Mutex, atomic::{ AtomicBool, AtomicU8, Ordering }, mpsc::Sender },
    task::{ Context, Poll, Wake, Waker },
};

pub type TaskFuture = Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>;

pub struct Task {
    future: TaskFuture,
    task_sender: Sender<Arc<Task>>,
    scheduled: AtomicBool,
    status: Arc<AtomicU8>,
    join_waker: Arc<Mutex<Option<Waker>>>,
    polling: Mutex<()>,
    on_panic: Box<dyn Fn() + Send + Sync>,
}
impl Task {
    pub fn new<F, T>(future: F, tx: Sender<Arc<Task>>, state: Arc<SharedState<T>>) -> Self
        where F: Future<Output = T> + Send + 'static, T: Send + 'static
    {
        let cloned_state = state.clone();
        let wrapped_future = async move {
            let output = future.await;
            cloned_state.complete(output);
        };
        let future: TaskFuture = Mutex::new(Some(Box::pin(wrapped_future)));

        let panic_state = state.clone();
        let on_panic = Box::new(move || {
            panic_state.set_panicked();
        });
        Self {
            future,
            task_sender: tx,
            scheduled: AtomicBool::new(false),
            status: state.status.clone(),
            join_waker: state.join_waker(),
            polling: Mutex::new(()),
            on_panic,
        }
    }

    pub fn set_waker(&self, waker: Waker) {
        *self.join_waker.lock().unwrap() = Some(waker);
    }

    pub fn set_scheduled(&self, val: bool) {
        self.scheduled.store(val, Ordering::Relaxed);
    }

    pub fn is_cancelled_requested(&self) -> bool {
        Status::from_u8(self.status.load(Ordering::Acquire)) == Status::CancelledRequested
    }
    pub fn set_status(&self, status: Status) {
        self.status.store(status as u8, Ordering::Release);
    }

    pub fn status(&self) -> Status {
        Status::from_u8(self.status.load(Ordering::Acquire))
    }

    pub fn poll(&self, ctx: &mut Context<'_>) {
        let _poll_guard = self.polling.lock().unwrap();

        match self.status() {
            Status::CancelledRequested => {
                self.future.lock().unwrap().take();
                self.set_status(Status::Cancelled);
                self.wake_joiner();
                return;
            }
            Status::Cancelled | Status::Finished | Status::Panicked => {
                self.future.lock().unwrap().take();
                return;
            }
            Status::Running => {}
        }

        let mut future = {
            let mut slot = self.future.lock().unwrap();

            match slot.take() {
                Some(future) => future,
                None => {
                    return;
                }
            }
        };

        let result = catch_unwind(AssertUnwindSafe(|| { future.as_mut().poll(ctx) }));

        match result {
            // The future panicked.
            Err(_) => {
                drop(future);
                (self.on_panic)();
            }

            // Cancellation was requested during polling.
            Ok(_) if self.is_cancelled_requested() => {
                drop(future);
                self.set_status(Status::Cancelled);
                self.wake_joiner();
            }

            // The future completed successfully.
            Ok(Poll::Ready(())) => {}

            // The future is still pending.
            Ok(Poll::Pending) => {
                *self.future.lock().unwrap() = Some(future);
            }
        }
    }

    pub fn schedule(self: &Arc<Self>) {
        if
            self.scheduled
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        {
            let _ = self.task_sender.send(self.clone());
        }
    }
    fn wake_joiner(&self) {
        let waker = self.join_waker.lock().unwrap().take();

        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.schedule();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.schedule();
    }
}
