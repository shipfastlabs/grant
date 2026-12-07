use std::convert::Infallible;

use crate::{Assignment, Store};

/// In-memory [`Store`], for tests and prototypes.
#[derive(Default, Debug, Clone)]
pub struct MemoryStore {
    rows: Vec<Assignment>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

impl Store for MemoryStore {
    type Error = Infallible;

    fn assignments(&self, user_id: &str) -> Result<Vec<Assignment>, Self::Error> {
        Ok(self
            .rows
            .iter()
            .filter(|a| a.user_id == user_id)
            .cloned()
            .collect())
    }

    fn insert(&mut self, assignment: Assignment) -> Result<(), Self::Error> {
        if !self.rows.contains(&assignment) {
            self.rows.push(assignment);
        }
        Ok(())
    }

    fn delete(&mut self, assignment: &Assignment) -> Result<(), Self::Error> {
        self.rows.retain(|a| a != assignment);
        Ok(())
    }
}
