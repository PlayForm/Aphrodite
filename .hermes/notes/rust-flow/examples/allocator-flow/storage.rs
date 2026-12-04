use std::alloc::{AllocError, Allocator, Layout, System};
use std::collections::TryReserveError;
use std::ptr::NonNull;

/// Maximum size of one requested block, in bytes.
pub(crate) struct LayoutLimit(pub(crate) usize);

// SAFETY: Each successful block comes from System and retains its alignment.
// Moving the wrapper does not move its allocations. A fitting layout for our
// reported block fits System's original block. The domain is always System.
unsafe impl Allocator for LayoutLimit {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() > self.0 {
            return Err(AllocError);
        }
        let block = Allocator::allocate(&System, layout)?;
        Ok(NonNull::slice_from_raw_parts(block.cast::<u8>(), layout.size()))
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: the caller returns a live block with a fitting layout once.
        unsafe { Allocator::deallocate(&System, ptr, layout) }
    }
}

#[derive(Debug)]
pub(crate) struct ReserveFailure<T> {
    pub(crate) value: T,
    pub(crate) reason: TryReserveError,
}

/// The private vector has exactly one live element.
pub(crate) struct Slot<T, A: Allocator>(Vec<T, A>);
/// The private vector is empty and has room for one element.
pub(crate) struct Vacant<T, A: Allocator>(Vec<T, A>);

impl<T, A: Allocator> Slot<T, A> {
    pub(crate) fn try_new_in(value: T, allocator: A) -> Result<Self, ReserveFailure<T>> {
        let mut cell = Vec::new_in(allocator);
        if let Err(reason) = cell.try_reserve_exact(1) {
            return Err(ReserveFailure { value, reason });
        }
        cell.push(value);
        Ok(Self(cell))
    }

    pub(crate) fn value(&self) -> &T { &self.0[0] }
    pub(crate) fn value_mut(&mut self) -> &mut T { &mut self.0[0] }

    pub(crate) fn take(mut self) -> (T, Vacant<T, A>) {
        let value = self.0.pop().expect("occupied slot");
        (value, Vacant(self.0))
    }

    pub(crate) fn extract(self) -> T {
        let (value, vacant) = self.take();
        vacant.reclaim();
        value
    }

    pub(crate) fn clear(self) -> Vacant<T, A> {
        let (value, vacant) = self.take();
        drop(value);
        vacant
    }

    pub(crate) fn dispose(self) { drop(self); }
}

impl<T, A: Allocator> Vacant<T, A> {
    pub(crate) fn fill(mut self, value: T) -> Slot<T, A> {
        self.0.push(value);
        Slot(self.0)
    }

    pub(crate) fn reclaim(self) { drop(self); }
}
