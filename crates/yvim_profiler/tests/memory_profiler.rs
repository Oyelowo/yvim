//! Integration test for the allocation-counting global allocator.

use yvim_profiler::memory::{MemoryProfiler, MemoryStats};

#[global_allocator]
static ALLOC: MemoryProfiler = MemoryProfiler::new();

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn tracks_allocations_and_deallocations() {
    let _guard = LOCK.lock().unwrap();
    let before = MemoryStats::current();

    let v: Vec<u8> = (0..100).collect();
    let capacity = v.capacity();

    let during = MemoryStats::current();
    assert!(
        during.allocations > before.allocations,
        "allocations should increase after a Vec allocation"
    );
    assert!(
        during.bytes_allocated >= before.bytes_allocated + capacity,
        "bytes_allocated should increase by at least the Vec capacity"
    );

    drop(v);

    let after = MemoryStats::current();
    assert!(
        after.deallocations > during.deallocations,
        "deallocations should increase after dropping the Vec"
    );
    assert!(
        after.bytes_deallocated >= during.bytes_deallocated + capacity,
        "bytes_deallocated should increase by at least the Vec capacity"
    );
    // We intentionally do not assert on `current_allocs` here: the global
    // allocator is shared with the test harness and any background threads, so
    // a concurrent allocation between snapshots can make the live count rise
    // even though our Vec was deallocated. The allocation/deallocation/byte
    // counters above already verify the Vec's lifecycle.
}

#[test]
fn stats_method_matches_current() {
    let _guard = LOCK.lock().unwrap();
    // Compare deltas across a controlled allocation so that any concurrent
    // allocations (from other tests sharing the global allocator) affect both
    // read paths equally.
    let before_method = ALLOC.stats();
    let before_assoc = MemoryStats::current();

    let _b = Box::new([0u8; 256]);

    let after_method = ALLOC.stats();
    let after_assoc = MemoryStats::current();

    assert_eq!(
        after_method
            .allocations
            .saturating_sub(before_method.allocations),
        after_assoc
            .allocations
            .saturating_sub(before_assoc.allocations)
    );
    assert_eq!(
        after_method
            .deallocations
            .saturating_sub(before_method.deallocations),
        after_assoc
            .deallocations
            .saturating_sub(before_assoc.deallocations)
    );
    assert_eq!(
        after_method
            .bytes_allocated
            .saturating_sub(before_method.bytes_allocated),
        after_assoc
            .bytes_allocated
            .saturating_sub(before_assoc.bytes_allocated)
    );
    assert_eq!(
        after_method
            .bytes_deallocated
            .saturating_sub(before_method.bytes_deallocated),
        after_assoc
            .bytes_deallocated
            .saturating_sub(before_assoc.bytes_deallocated)
    );
}

#[test]
fn tracks_realloc_as_dealloc_then_alloc() {
    let _guard = LOCK.lock().unwrap();
    use std::alloc::{GlobalAlloc, Layout};

    let before = MemoryStats::current();

    unsafe {
        let layout = Layout::from_size_align(32, 8).unwrap();
        let ptr = ALLOC.alloc(layout);
        assert!(!ptr.is_null());

        let during = MemoryStats::current();
        assert!(
            during.allocations > before.allocations,
            "alloc should count as an allocation"
        );

        let new_ptr = ALLOC.realloc(ptr, layout, 64);
        assert!(!new_ptr.is_null());

        let after = MemoryStats::current();
        assert!(
            after.deallocations > during.deallocations,
            "realloc should count as a deallocation of the old block"
        );
        assert!(
            after.allocations > during.allocations,
            "realloc should count as an allocation of the new block"
        );
        assert!(
            after.bytes_deallocated >= during.bytes_deallocated + 32,
            "realloc should record deallocation of the old size"
        );
        assert!(
            after.bytes_allocated >= during.bytes_allocated + 64,
            "realloc should record allocation of the new size"
        );

        ALLOC.dealloc(new_ptr, Layout::from_size_align(64, 8).unwrap());
    }
}

#[test]
fn tracks_box_allocations() {
    let _guard = LOCK.lock().unwrap();
    let before = MemoryStats::current();

    let b = Box::new([0u8; 256]);
    let during = MemoryStats::current();
    assert!(during.allocations > before.allocations);
    assert!(during.bytes_allocated > before.bytes_allocated);

    drop(b);
    let after = MemoryStats::current();
    assert!(after.deallocations > during.deallocations);
    assert!(after.bytes_deallocated > during.bytes_deallocated);
}

#[test]
fn stats_invariants_hold_under_allocations() {
    let _guard = LOCK.lock().unwrap();
    let before = MemoryStats::current();

    let v: Vec<u8> = (0..64).collect();
    let during = MemoryStats::current();
    assert_eq!(
        during.current_bytes,
        during
            .bytes_allocated
            .saturating_sub(during.bytes_deallocated)
    );
    assert_eq!(
        during.current_allocs,
        during.allocations.saturating_sub(during.deallocations)
    );

    drop(v);
    let after = MemoryStats::current();
    assert_eq!(
        after.current_bytes,
        after
            .bytes_allocated
            .saturating_sub(after.bytes_deallocated)
    );
    assert_eq!(
        after.current_allocs,
        after.allocations.saturating_sub(after.deallocations)
    );

    // Live counters should not be higher after dropping the allocation.
    assert!(after.current_bytes <= during.current_bytes);
    assert!(after.current_allocs <= during.current_allocs);

    // Cumulative counters should be monotonic.
    assert!(after.allocations >= before.allocations);
    assert!(after.deallocations >= before.deallocations);
    assert!(after.bytes_allocated >= before.bytes_allocated);
    assert!(after.bytes_deallocated >= before.bytes_deallocated);
}
