use std::time::{ SystemTime, UNIX_EPOCH };

use rasync::runtime::Runtime;

fn main() {
    let rt = Runtime::new();
    let handle = rt.handle();

    rt.block_on(async move {
        let task1 = handle.spawn(async move {
            println!("Task 1: Starting...");
            panic!("Task 1 panicked explicitly!");
            42;
        });
        let task2 = handle.spawn(async move {
            println!("Task 2: Starting...");

            let random = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .subsec_nanos() as u64;

            let number = random % 2;

            println!("Task 2: Generated number: {number}");

            // 50% chance of an out-of-bounds panic.
            let index = if number == 0 { 3 } else { 1 };

            let values = [10, 20, 30];
            let value = values[index];

            println!("Task 2: Result: {value}");
            value
        });

        task1.await;
        task2.await
    });
}
