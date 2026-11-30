use std::thread::{self, ThreadId};

use crate::*;
use sync::RwLock;
use mem::smallbox;

smallbox! {
    pub struct Init<U>: Fn [() -> U] + Send + Sync
}

unsafe impl<T> Send for Init<T, 64> {}
unsafe impl<T> Sync for Init<T, 64> {}

pub struct PerThread<T> {
    per_thread: RwLock<HashMap<ThreadId, T>>,
    init: Init<T, 64>,
}

impl<T> PerThread<T> {

    #[inline]
    pub fn new<F>(init: F) -> Self
        where
            F: Fn() -> T,
            F: Send + Sync + 'static
    {
        Self {
            per_thread: RwLock::default(),
            init: Init::new(init),
        }
    }

    #[inline]
    pub fn get(&self) -> T
        where T: Clone,
    {
        let id = thread::current().id();
        let map = self.per_thread.read();
        if let Some(t) = map.get(&id).cloned() {
            return t
        }
        drop(map);
        let mut map = self.per_thread.write();
        let t = map.entry(id)
            .or_insert((self.init)());
        t.clone()
    }
}
