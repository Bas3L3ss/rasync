use std::{ sync::Arc, time::Duration };

use rasync::runtime::{ Runtime, sleep };

fn main() {
    let rt = Runtime::new();

    let handle = Arc::new(rt.handle());

    rt.block_on(async move {
        let t1 = handle.spawn(async {
            println!("Start expensive");

            sleep(Duration::from_secs(2)).await;
            println!("Done expensive 1");

            sleep(Duration::from_secs(2)).await;
            println!("Done expensive 2");

            sleep(Duration::from_secs(2)).await;
            println!("End expensive");
        });

        let t2 = handle.spawn(async {
            println!("Start cheap");

            sleep(Duration::from_millis(1)).await;

            println!("End cheap");
        });

        t1.await;
        t2.await;
    })
}
