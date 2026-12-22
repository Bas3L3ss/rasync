use std::{ future::Future, pin::Pin, task::{ Context, Poll }, thread };

pub struct Executor {}

impl Executor {
    pub fn new() -> Self {
        Self {}
    }

    pub fn run<F: Future>(&self, mut future: Pin<Box<F>>, ctx: &mut Context) -> F::Output {
        loop {
            match future.as_mut().poll(ctx) {
                Poll::Ready(output) => {
                    return output;
                }

                Poll::Pending => {
                    thread::park();
                }
            }
        }
    }
}
