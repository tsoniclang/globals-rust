use crate::network_pool::{NativePool, clearIdle};
use std::cell::RefCell;
use tsonic_runtime::wait;

thread_local! {
 static IDLE:RefCell<Option<NativePool>>=const{RefCell::new(None)};
}
/// tsonic:loop
pub fn fetchPool() -> NativePool {
    IDLE.with_borrow_mut(|slot| {
        if let Some(pool) = slot {
            return pool.clone();
        }
        let pool = NativePool::new(8, 64, 4_000_000_000, true, true);
        if wait::at_end(|| {
            if let Some(pool) = IDLE.take() {
                clearIdle(&pool)
            }
            Ok(())
        })
        .is_ok()
        {
            *slot = Some(pool.clone());
        }
        pool
    })
}
