use std::{ sync::Arc, thread, time::Duration };

use rasync::runtime::{ Runtime, yield_now };

fn main() {
    let rt = Runtime::new();

    let handle = Arc::new(rt.handle());

    rt.block_on(async move {
        let t_expensive = handle.spawn(async {
            dbg!("Start expensive");

            thread::sleep(Duration::from_secs(2));
            dbg!("Done expensive 1");
            yield_now().await;

            thread::sleep(Duration::from_secs(2));
            dbg!("Done expensive 2");
            yield_now().await;

            thread::sleep(Duration::from_secs(2));
            dbg!("Done expensive 3");
            yield_now().await;

            dbg!("End expensive");

            32
        });
        let t_cheap = handle.spawn(async {
            dbg!("Start cheap");

            thread::sleep(Duration::from_millis(1));

            dbg!("End cheap");

            43
        });

        let expensive = t_expensive.await;
        let cheap = t_cheap.await;
    })
}
