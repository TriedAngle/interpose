use std::sync::atomic::{AtomicUsize, Ordering};
use interpose::{interpose, real};

static MALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);
static FREE_COUNT: AtomicUsize = AtomicUsize::new(0);

interpose! {
    malloc(size: libc::size_t) -> *mut libc::c_void {
        MALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        let result = real!(malloc(size));
        result
    }
}

interpose! {
    free(ptr: *mut libc::c_void) -> () {
        if !ptr.is_null() {
            FREE_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        real!(free(ptr));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn get_malloc_count() -> usize {
    MALLOC_COUNT.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub extern "C" fn get_free_count() -> usize {
    FREE_COUNT.load(Ordering::Relaxed)
}