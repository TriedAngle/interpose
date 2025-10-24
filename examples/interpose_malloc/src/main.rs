use interpose_malloc::{get_free_count, get_malloc_count};

fn main() {
    println!("=== Malloc Interposition Demo ===\n");

    let initial = get_malloc_count();
    println!("Initial malloc count: {}", initial);

    println!("\n1. Creating a Vec with capacity 10...");
    let mut vec = Vec::with_capacity(10);
    println!("   Malloc count: {}", get_malloc_count());

    println!("\n2. Pushing 20 items (will cause reallocation)...");
    for i in 0..20 {
        vec.push(i);
    }
    println!("   Malloc count: {}", get_malloc_count());

    println!("\n3. String allocation");
    let s = String::from("Hello World! I am self allocating!");
    println!("   String: {}", s);
    println!("   Malloc count: {}", get_malloc_count());

    println!("\n4. Creating a Box...");
    let boxed = Box::new([0u8; 1024]);
    println!("   Malloc count: {}", get_malloc_count());

    println!("\n5. Creating and inserting into HashMap...");
    let mut map = std::collections::HashMap::new();
    for i in 0..10 {
        map.insert(i, i * 2);
    }
    println!("   Malloc count: {}", get_malloc_count());

    println!("\n6. Dropping all allocations...");
    drop(vec);
    drop(s);
    drop(boxed);
    drop(map);
    println!("   Free count: {}", get_free_count());

    println!("\nTotal malloc calls: {}", get_malloc_count());
    println!("Total free calls: {}", get_free_count());
}
