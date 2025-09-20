use std::{cell::Cell, fmt};

/// The `GcHeader` contains the `GcBox`'s and `EphemeronBox`'s current state for the `Collector`'s
/// Mark/Sweep as well as a pointer to the next node in the heap.
///
/// `ref_count` is the number of Gc instances, and `non_root_count` is the number of
/// Gc instances in the heap. `non_root_count` also includes Mark Flag bit.
///
/// The next node is set by the `Allocator` during initialization and by the
/// `Collector` during the sweep phase.
pub(crate) struct GcHeader {
    reachable: Cell<bool>,
    marked: Cell<bool>,
}

impl GcHeader {
    /// Creates a new [`GcHeader`] with a root of 1 and next set to None.
    pub(crate) fn new() -> Self {
        Self {
            reachable: Cell::new(false),
            marked: Cell::new(false),
        }
    }

    /// Increments [`GcHeader`]'s non-roots count.
    pub(crate) fn set_reachable(&self) {
        self.reachable.set(true);
    }

    /// Decreases [`GcHeader`]'s current non-roots count.
    pub(crate) fn reset_reachable(&self) {
        self.reachable.set(false);
    }

    /// Returns a bool for whether [`GcHeader`]'s mark bit is 1.
    pub(crate) fn is_marked(&self) -> bool {
        self.marked.get()
    }

    /// Check if the gc object is reachable.
    ///
    /// # Note
    ///
    /// This only gives valid result if the we have run through the
    /// tracing non roots phase.
    #[inline]
    pub(crate) fn is_reachable(&self) -> bool {
        self.reachable.get()
    }

    /// Sets [`GcHeader`]'s mark bit to 1.
    pub(crate) fn mark(&self) {
        self.marked.set(true);
    }

    /// Sets [`GcHeader`]'s mark bit to 0.
    pub(crate) fn unmark(&self) {
        self.marked.set(false);
    }
}

impl fmt::Debug for GcHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GcHeader")
            .field("marked", &self.is_marked())
            .field("reachable", &self.is_reachable())
            .finish_non_exhaustive()
    }
}
