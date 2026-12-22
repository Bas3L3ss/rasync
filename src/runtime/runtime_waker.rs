use std::{ sync::Arc, task::Wake, thread };

pub struct RunTimeWaker(pub thread::Thread);

impl Wake for RunTimeWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}
