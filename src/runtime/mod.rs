pub struct Runtime {}

impl Runtime {
    pub fn new() -> Self {
        Self {}
    }

    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        unimplemented!()
    }
}
