//! Simple allocation counter usable as a `#[global_allocator]`.
//!
//! The counter is global, so only one [`MemoryProfiler`] needs to be installed
//! per binary via `#[global_allocator]`.
//!
//! # Example
//!
//! ```ignore
//! use yvim_profiler::memory::MemoryProfiler;
//!
//! #[global_allocator]
//! static ALLOC: MemoryProfiler = MemoryProfiler::new();
//! ```

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A thin wrapper around the system allocator that tracks allocation counters.
#[derive(Debug, Default)]
pub struct MemoryProfiler;

impl MemoryProfiler {
    /// Create a new allocator wrapper.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Return a snapshot of the current allocation counters.
    #[must_use]
    pub fn stats(&self) -> MemoryStats {
        MemoryStats::current()
    }
}

/// Snapshot of memory profiling counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemoryStats {
    /// Total number of allocation calls observed.
    pub allocations: usize,
    /// Total number of deallocation calls observed.
    pub deallocations: usize,
    /// Total bytes requested through allocations.
    pub bytes_allocated: usize,
    /// Total bytes released through deallocations.
    pub bytes_deallocated: usize,
    /// Bytes currently allocated (not yet deallocated).
    pub current_bytes: usize,
    /// Number of allocations currently live.
    pub current_allocs: usize,
}

struct Counters {
    allocations: AtomicUsize,
    deallocations: AtomicUsize,
    bytes_allocated: AtomicUsize,
    bytes_deallocated: AtomicUsize,
}

static COUNTERS: Counters = Counters {
    allocations: AtomicUsize::new(0),
    deallocations: AtomicUsize::new(0),
    bytes_allocated: AtomicUsize::new(0),
    bytes_deallocated: AtomicUsize::new(0),
};

unsafe impl GlobalAlloc for MemoryProfiler {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            COUNTERS.allocations.fetch_add(1, Ordering::Relaxed);
            COUNTERS
                .bytes_allocated
                .fetch_add(layout.size(), Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        COUNTERS.deallocations.fetch_add(1, Ordering::Relaxed);
        COUNTERS
            .bytes_deallocated
            .fetch_add(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            // Treat a successful realloc as one deallocation and one allocation.
            COUNTERS.deallocations.fetch_add(1, Ordering::Relaxed);
            COUNTERS
                .bytes_deallocated
                .fetch_add(layout.size(), Ordering::Relaxed);
            COUNTERS.allocations.fetch_add(1, Ordering::Relaxed);
            COUNTERS
                .bytes_allocated
                .fetch_add(new_size, Ordering::Relaxed);
        }
        new_ptr
    }
}

impl MemoryStats {
    /// Read the current counters.
    #[must_use]
    pub fn current() -> Self {
        let allocations = COUNTERS.allocations.load(Ordering::Relaxed);
        let deallocations = COUNTERS.deallocations.load(Ordering::Relaxed);
        let bytes_allocated = COUNTERS.bytes_allocated.load(Ordering::Relaxed);
        let bytes_deallocated = COUNTERS.bytes_deallocated.load(Ordering::Relaxed);
        Self {
            allocations,
            deallocations,
            bytes_allocated,
            bytes_deallocated,
            current_bytes: bytes_allocated.saturating_sub(bytes_deallocated),
            current_allocs: allocations.saturating_sub(deallocations),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_stats_default_zero() {
        let stats = MemoryStats::default();
        assert_eq!(stats.allocations, 0);
        assert_eq!(stats.deallocations, 0);
        assert_eq!(stats.bytes_allocated, 0);
        assert_eq!(stats.bytes_deallocated, 0);
        assert_eq!(stats.current_bytes, 0);
        assert_eq!(stats.current_allocs, 0);
    }

    #[test]
    fn test_memory_stats_copy_and_eq() {
        let a = MemoryStats {
            allocations: 1,
            deallocations: 2,
            bytes_allocated: 100,
            bytes_deallocated: 50,
            current_bytes: 50,
            current_allocs: 0,
        };
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn test_memory_profiler_new_is_const() {
        // Compile-time check that `MemoryProfiler::new()` can be used in a const context.
        const _ALLOC: MemoryProfiler = MemoryProfiler::new();
    }

    #[test]
    fn qc_memory_stats_invariants() {
        fn prop(
            (allocations, deallocations, bytes_allocated, bytes_deallocated): (
                usize,
                usize,
                usize,
                usize,
            ),
        ) -> bool {
            let stats = MemoryStats {
                allocations,
                deallocations,
                bytes_allocated,
                bytes_deallocated,
                current_bytes: bytes_allocated.saturating_sub(bytes_deallocated),
                current_allocs: allocations.saturating_sub(deallocations),
            };
            stats.current_bytes == bytes_allocated.saturating_sub(bytes_deallocated)
                && stats.current_allocs == allocations.saturating_sub(deallocations)
                && stats.current_bytes <= bytes_allocated
                && stats.current_allocs <= allocations
        }
        quickcheck::quickcheck(prop as fn((usize, usize, usize, usize)) -> bool);
    }
}
