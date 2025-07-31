//! Pointers represents the External types returned by the Boa Garbage Collector

mod ephemeron;
mod gc;
mod gc_tagged;
mod weak;
mod weak_map;

pub use ephemeron::Ephemeron;
pub use gc::{Gc, GcErased};
pub use gc_tagged::{TaggedGc, UnwrappedTaggedGcRef};
pub use weak::WeakGc;
pub use weak_map::WeakMap;

pub(crate) use gc::NonTraceable;
pub(crate) use weak_map::RawWeakMap;
