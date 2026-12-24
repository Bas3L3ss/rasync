use std::time::Duration;

use rasync::runtime::Runtime;

fn main() {
    let rt = Runtime::new();
    let handle = rt.handle();

    rt.block_on(async move {
        handle.sleep(Duration::from_secs(1)).await;

        // Expensive task
        let handle1 = handle.clone();

        let t1 = handle.spawn(async move {
            println!("Start expensive");

            std::thread::sleep(Duration::from_secs(3));

            println!("Done expensive 1");

            handle1.yield_now().await;

            handle1.sleep(Duration::from_secs(1)).await;

            // Nested task
            let handle2 = handle1.clone();

            let t3 = handle1.spawn(async move {
                println!("Nested task");

                handle2.sleep(Duration::from_secs(1)).await;

                handle2.yield_now().await;

                println!("Nested task completed");
            });

            t3.await;

            println!("End expensive");
        });

        // Cheap task
        let handle3 = handle.clone();

        let t2 = handle.spawn(async move {
            println!("Start cheap");

            handle3.sleep(Duration::from_millis(1)).await;

            println!("End cheap");
        });

        t1.await;
        t2.await;
    });
}
