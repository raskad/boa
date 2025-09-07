use crate::{Gc, GcBox, Trace};
use std::{
    mem::ManuallyDrop,
    ptr::{self, NonNull},
};

/// A pointer that can be tagged with an `usize`.
///
/// Only pointers with a minimum alignment of 2-bytes are valid, and the tag must have its most
/// significant bit (MSB) unset. In other words, the tag must fit inside `usize::BITS - 1` bits.
/// Using pointers that are not 2-byte aligned won't cause Undefined Behavior, but it could cause
/// logical errors where the pointer is interpreted as an `usize` instead.
///
/// # Representation
///
/// If the least significant bit (LSB) of the internal [`NonNull`] is set (1), then the pointer
/// address represents a tag where the remaining bits store the tag. Otherwise, the whole pointer
/// represents the pointer itself.
///
/// It uses [`NonNull`], which guarantees that [`Tagged`] can use the "null pointer optimization"
/// to optimize the size of [`Option<Tagged>`].
///
/// # Provenance
///
/// This struct stores a [`NonNull<T>`] instead of a [`NonZeroUsize`][std::num::NonZeroUsize]
/// in order to preserve the provenance of our valid heap pointers.
/// On the other hand, all index values are just casted to invalid pointers, because we don't need to
/// preserve the provenance of [`usize`] indices.
///
/// [tagged_wp]: https://en.wikipedia.org/wiki/Tagged_pointer
#[derive(Debug)]
pub struct TaggedGc<T: Trace + 'static>(ManuallyDrop<Gc<T>>);

impl<T: Trace> TaggedGc<T> {
    /// Creates a new, tagged [`TaggedGc`] pointer from an integer.
    ///
    /// # Requirements
    ///
    /// - `tag` must fit inside `usize::BITS - 1` bits
    #[inline]
    #[must_use]
    pub const fn from_tag(tag: usize) -> Self {
        let addr = (tag << 1) | 1;
        // SAFETY: `addr` is never zero, since we always set its LSB to 1
        unsafe {
            Self(ManuallyDrop::new(Gc::from_raw(NonNull::new_unchecked(
                ptr::without_provenance_mut(addr),
            ))))
        }
    }

    /// Creates a new [`TaggedGc`] pointer from a raw pointer.
    ///
    /// # Requirements
    ///
    /// - `ptr` must have an alignment of at least 2.
    ///
    /// # Safety
    ///
    /// - `ptr` must be non null.
    #[inline]
    #[must_use]
    pub const fn from_gc(gc: Gc<T>) -> Self {
        Self(ManuallyDrop::new(gc))
    }

    /// Unwraps the [`TaggedGc`] pointer.
    #[inline]
    #[must_use]
    pub fn unwrap_ref(&self) -> UnwrappedTaggedGcRef<'_, T> {
        let addr = self.0.inner_ptr().addr().get();
        if addr & 1 == 0 {
            UnwrappedTaggedGcRef::Ptr(&self.0)
        } else {
            UnwrappedTaggedGcRef::Tag(addr >> 1)
        }
    }

    /// Gets the inner pointer.
    ///
    /// This may be a pointer or a tag, you can use
    /// [`Self::is_tagged()`] to check.
    #[inline]
    #[must_use]
    pub fn as_inner_ptr(&self) -> NonNull<GcBox<T>> {
        self.0.inner_ptr()
    }
}

impl<T: Trace + 'static> Clone for TaggedGc<T> {
    fn clone(&self) -> Self {
        // Only call `Gc::clone` if the pointer is not a tag.
        // match self.unwrap_ref() {
        //     UnwrappedTaggedGcRef::Ptr(gc) => Self::from_gc(*gc),
        //     UnwrappedTaggedGcRef::Tag(tag) => Self::from_tag(tag),
        // }
        *self
    }
}

impl<T: Trace> Copy for TaggedGc<T> {}

// impl<T: Trace + 'static> Drop for TaggedGc<T> {
//     fn drop(&mut self) {
//         // dbg!(core::any::type_name::<T>());
//         let addr = self.0.inner_ptr().addr().get();
//         if addr & 1 == 0 {
//             // SAFETY: We have checked that the pointer is not a tag, so we can safely drop it.
//             unsafe {
//                 ManuallyDrop::drop(&mut self.0);
//             }
//         }
//     }
// }

/// The unwrapped value of a [`TaggedGc`] pointer.
#[derive(Debug, Clone, Copy)]
pub enum UnwrappedTaggedGcRef<'a, T: Trace + 'static> {
    /// Pointer variant.
    Ptr(&'a Gc<T>),
    /// Tag variant.
    Tag(usize),
}
