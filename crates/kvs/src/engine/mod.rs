use crate::Result;

mod inmemory;

pub trait Engine<K, V> {
    fn get(&self, k: &K) -> Result<Option<V>>;
    fn set(&mut self, k: K, v: V) -> Result<()>;
    fn remove(&mut self, k: &K) -> Result<()>;
}
