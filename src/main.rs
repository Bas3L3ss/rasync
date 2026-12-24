use std::{ sync::Arc, time::Duration };

use rasync::{ runtime::Runtime, wait };

fn main() {
    let rt = Arc::new(Runtime::new()); // entry

    let handle = rt.handle();

    rt.block_on(async move {
        handle.sleep(Duration::from_secs(1)).await;

        let cloned = handle.clone();

        let t1 = handle.spawn(async move {
            println!("Start expensive");

            wait(Duration::from_secs(3));
            println!("Done expensive 1");

            cloned.yield_now().await;

            cloned.sleep(Duration::from_secs(1)).await;
            println!("Done async expensive 2");
            cloned.sleep(Duration::from_secs(1)).await;

            println!("End expensive");
        });
        let cloned = handle.clone();

        let t2 = handle.spawn(async move {
            println!("Start cheap");

            cloned.sleep(Duration::from_millis(1)).await;

            println!("End cheap");
        });

        t1.await;
        t2.await;
    });
}
