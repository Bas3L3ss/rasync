use std::{ pin::Pin, sync::{ Arc }, task::{ Context, Poll }, time::{ Duration, Instant } };

use uuid::Uuid;

use crate::runtime::Timer;

pub struct Sleep {
    id: Uuid,
    deadline: Instant,
    timer: Arc<Timer>,
}

impl Sleep {
    pub fn new(timer: Arc<Timer>, duration: Duration) -> Self {
        Sleep {
            id: Uuid::new_v4(),
            deadline: Instant::now() + duration,
            timer,
        }
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if Instant::now() >= self.deadline {
            return Poll::Ready(());
        }

        self.timer.register(self.id, self.deadline, cx.waker().clone());

        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        self.timer.remove(self.id);
    }
}
