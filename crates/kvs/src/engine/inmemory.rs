use crate::{arena::ArenaTree, engine::Engine};
use crate::{KvsError, Result};
use std::fmt::Debug;
struct InMemory<K, V> {
    bst: ArenaTree<K, V>,
}

impl<K, V> InMemory<K, V> {
    #[must_use]
    fn new() -> Self {
        Self {
            bst: ArenaTree::new(),
        }
    }
}

impl<K: Ord + Debug, V: Clone + Debug> Engine<K, V> for InMemory<K, V> {
    fn get(&self, k: &K) -> Result<Option<V>> {
        let node = self.bst.find(k).ok_or(crate::KvsError::NotFound)?;
        Ok(Some(self.bst.get_value(node).clone()))
    }

    fn set(&mut self, k: K, v: V) -> Result<()> {
        let _ = self.bst.insert(k, v);
        Ok(())
    }

    fn remove(&mut self, k: &K) -> Result<()> {
        let node = self.bst.find(k).ok_or(KvsError::NotFound)?;

        match self.bst.remove(node) {
            None => Err(KvsError::NotFound),
            Some(_) => Ok(()),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn sanity() {
        let mut i = InMemory::new();
        assert!(i.set(1, 10).is_ok());
        assert!(i.get(&1).is_ok());
        assert!(i.remove(&1).is_ok());
    }
}
