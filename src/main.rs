use std::{ sync::Arc, time::Duration };

use rasync::{ runtime::{ Runtime, sleep, yield_now }, wait };

fn main() {
    let rt = Runtime::new();

    let handle = Arc::new(rt.handle());

    let timer_cloned = rt.timer().clone();

    rt.block_on(async move {
        sleep(Duration::from_secs(1), timer_cloned.clone()).await;

        let timer_clone = timer_cloned.clone();
        let t1 = handle.spawn(async move {
            println!("Start expensive");

            wait(Duration::from_secs(3));
            println!("Done expensive 1");

            yield_now().await;

            sleep(Duration::from_secs(1), timer_clone.clone()).await;
            println!("Done async expensive 2");
            sleep(Duration::from_secs(1), timer_clone.clone()).await;

            println!("End expensive");
        });

        let timer_clone2 = timer_cloned.clone();

        let t2 = handle.spawn(async move {
            println!("Start cheap");

            sleep(Duration::from_millis(1), timer_clone2.clone()).await;

            println!("End cheap");
        });

        t1.await;
        t2.await;
    });
}
