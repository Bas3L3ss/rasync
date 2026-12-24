#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Status {
    Running = 0,
    Finished = 1,
    Panicked = 2,
    CancelledRequested = 3,
    Cancelled = 4,
}

impl Status {
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Running,
            1 => Self::Finished,
            2 => Self::Panicked,
            3 => Self::CancelledRequested,
            4 => Self::Cancelled,
            _ => unreachable!("Invalid task status"),
        }
    }
}
