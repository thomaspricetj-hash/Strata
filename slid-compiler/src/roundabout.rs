use std::collections::VecDeque;
use parking_lot::Mutex;

pub struct Roundabout {
    buf: Mutex<VecDeque<String>>,
    capacity: usize,
    dropped: Mutex<usize>,
}

impl Roundabout {
    pub fn new(capacity: usize) -> Self {
        Self { buf: Mutex::new(VecDeque::new()), capacity, dropped: Mutex::new(0) }
    }
    pub fn put(&self, item: String) {
        let mut buf = self.buf.lock();
        if buf.len() >= self.capacity {
            buf.pop_front();
            *self.dropped.lock() += 1;
        }
        buf.push_back(item);
    }
    pub fn get(&self) -> Option<String> {
        let mut buf = self.buf.lock();
        buf.pop_front()
    }
    pub fn stats(&self) -> (usize, usize, usize) {
        let buf = self.buf.lock();
        let dropped = *self.dropped.lock();
        (buf.len(), self.capacity, dropped)
    }
}
