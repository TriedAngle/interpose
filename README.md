# Function Interposition Demo
replace any existing function in rust

## run
```
cargo build
LD_PRELOAD=./target/debug/libinterpose_malloc.so ./target/debug/interpose_malloc
```
> [!NOTE]
> when building the main function in release, it may optimize away some allocations.

## How it works
1. **lib.rs** provides the interposed `malloc` and `free` functions with `#[no_mangle]`
2. When loaded via `LD_PRELOAD`, these functions intercept all malloc/free calls
3. They use `dlsym(RTLD_NEXT, ...)` to find and call the real libc functions
4. Atomic counters track the number of calls
5. **main.rs** performs allocations and queries the counters to show interposition working