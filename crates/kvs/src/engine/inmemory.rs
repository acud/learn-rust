use crate::Result;
use crate::{arena::ArenaTree, engine::Engine};

struct InMemory<K, V> {
    bst: ArenaTree<K, V>,
}

impl<K, V> InMemory<K, V> {
    fn new() -> Self {
        Self {
            bst: ArenaTree::new(),
        }
    }
}

impl<K: Ord, V: Clone> Engine<K, V> for InMemory<K, V> {
    fn get(&self, k: &K) -> Result<Option<V>> {
        let node = self.bst.find(k).ok_or(crate::KvsError::NotFound)?;
        Ok(Some(self.bst.get_value(node).clone()))
    }

    fn set(&mut self, k: K, v: V) -> Result<()> {
        let _ = self.bst.insert(k, v);
        Ok(())
    }

    fn remove(&mut self, k: &K) -> Result<()> {
        todo!()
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
    }
}
