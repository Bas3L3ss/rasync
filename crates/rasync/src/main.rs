use std::{ time::Duration };

use rasync::runtime::Runtime;

fn main() {
    let rt = Runtime::new();
    let handle = rt.handle();

    rt.block_on(async move {
        let handleclone = handle.clone();
        let t1 = handle.spawn(async move { println!("cheap") });

        let t2 = handle.spawn(async move {
            handleclone.sleep(Duration::from_secs(22)).await;
            42
        });

        t2.cancel();

        t1.await;

        dbg!(t2.await);
    });
}
