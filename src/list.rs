//! Lists: chains of shared links that never change, so putting an item in
//! front, or taking the first one off, copies nothing.

use std::sync::Arc;

use crate::value::{Value, defer, free};

/// Empty, or a first item and the list of the others. A clone shares the links.
#[derive(Debug, Clone, Default)]
pub(crate) struct List(Option<Arc<Node>>);

#[derive(Debug)]
struct Node {
    head: Value,
    tail: List,
    /// Items from here on, so counting them needs no walk.
    len: usize,
}

impl List {
    /// This list with `head` in front of it.
    pub fn prepend(self, head: Value) -> List {
        // Can't overflow: every item counted is a link in memory.
        let len = self.len() + 1;
        List(Some(Arc::new(Node {
            head,
            tail: self,
            len,
        })))
    }

    pub fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |node| node.len)
    }

    /// The first item and the rest, or nothing if the list is empty.
    pub fn split(&self) -> Option<(&Value, &List)> {
        self.0.as_deref().map(|node| (&node.head, &node.tail))
    }

    /// For `free`: if nothing else holds the first link, moves what it holds
    /// to `pending`.
    pub fn take_apart(self, pending: &mut Vec<Value>) {
        if let Some(mut node) = self.0.and_then(Arc::into_inner) {
            node.take_values(pending);
        }
    }
}

impl Node {
    /// Leaves the link holding nothing, so dropping it goes no deeper.
    fn take_values(&mut self, pending: &mut Vec<Value>) {
        defer(std::mem::replace(&mut self.head, Value::Nil), pending);
        defer(Value::List(std::mem::take(&mut self.tail)), pending);
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        let mut pending = Vec::new();
        self.take_values(&mut pending);
        free(pending);
    }
}
