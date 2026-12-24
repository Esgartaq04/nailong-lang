//! What the function being parsed needs from outside it, worked out as it is
//! read. That is one pass, however deeply closures nest.

use std::collections::HashSet;

#[derive(Default)]
pub(crate) struct Names<'a> {
    /// Parameters, pattern names and `let`s of this function that can be seen here.
    bound: HashSet<&'a str>,
    /// `bound` in the order it grew, so the end of a block can shrink it again.
    order: Vec<&'a str>,
    /// Names read where this function had not bound them.
    pub free: HashSet<&'a str>,
}

impl<'a> Names<'a> {
    /// False if the name could be seen already.
    pub fn bind(&mut self, name: &'a str) -> bool {
        let new = self.bound.insert(name);
        if new {
            self.order.push(name);
        }
        new
    }

    pub fn read(&mut self, name: &'a str) {
        if !self.bound.contains(name) {
            self.free.insert(name);
        }
    }

    pub fn block_start(&self) -> usize {
        self.order.len()
    }

    /// Forgets what the block that began at `start` bound.
    pub fn block_end(&mut self, start: usize) {
        for name in self.order.drain(start..) {
            self.bound.remove(name);
        }
    }
}
