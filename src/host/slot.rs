use std::ptr;
use std::sync::atomic::Ordering;

/// Single-owner mailbox between the UI and render thread. Swapping in a
/// prebuilt playback state returns any superseded state to the caller.
pub(super) struct Slot<T: Send>(std::sync::atomic::AtomicPtr<T>);

impl<T: Send> Slot<T> {
    pub fn new() -> Self {
        Self(std::sync::atomic::AtomicPtr::new(ptr::null_mut()))
    }

    pub fn swap(&self, next: Option<Box<T>>) -> Option<Box<T>> {
        let old = self.0.swap(
            next.map_or(ptr::null_mut(), Box::into_raw),
            Ordering::AcqRel,
        );
        if old.is_null() {
            return None;
        }
        // SAFETY: Only this method publishes pointers, each from a unique
        // Box. Only the swap removing it can reclaim it. No borrowed pointer
        // ever escapes, and T can be transferred between threads.
        Some(unsafe { Box::from_raw(old) })
    }

    pub fn empty(&self) -> bool {
        self.0.load(Ordering::Acquire).is_null()
    }
}
impl<T: Send> Drop for Slot<T> {
    fn drop(&mut self) {
        self.swap(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_mailbox_transfers_ownership_and_reclaims_pending_values() {
        use std::sync::Arc;
        let value = Arc::new(());
        let slot = Slot::new();
        assert!(slot.swap(Some(Box::new(value.clone()))).is_none());
        let old = std::thread::scope(|scope| {
            scope
                .spawn(|| slot.swap(Some(Box::new(value.clone()))))
                .join()
                .unwrap()
        });
        assert!(Arc::ptr_eq(&value, &old.unwrap()));
        assert_eq!(Arc::strong_count(&value), 2);
        drop(slot);
        assert_eq!(Arc::strong_count(&value), 1);
    }
}
