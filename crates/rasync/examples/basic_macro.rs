use std::time::Duration;

use rasync::{ rasync, runtime::Runtime, wait };

#[rasync]
fn main() {
    let rt = Runtime::new();

    block_on!(rt, {
        sleep!(Duration::from_secs(1)).await;

        let t1 = spawn!({
            println!("Start expensive");

            wait(Duration::from_secs(3));

            println!("Done expensive 1");

            yield_now!().await;

            sleep!(Duration::from_secs(1)).await;

            let t3 = spawn!({
                println!("Nested task");

                sleep!(Duration::from_secs(1)).await;

                yield_now!().await;

                println!("Nested task completed");
            });

            t3.await;

            println!("End expensive");
        });

        let t2 = spawn!({
            println!("Start cheap");

            sleep!(Duration::from_millis(1)).await;

            println!("End cheap");
        });

        t1.await;
        t2.await;
    });
}
