use std::time::Duration;

use rasync::{ runtime::Runtime, wait };

fn main() {
    let rt = Runtime::new();

    {
        let __rasync_handle_0 = rt.handle();

        rt.block_on(async move {
            __rasync_handle_0.sleep(Duration::from_secs(1)).await;

            let t1 = {
                let __rasync_handle_1 = __rasync_handle_0.clone();

                __rasync_handle_0.spawn(async move {
                    println!("Start expensive");

                    wait(Duration::from_secs(3));

                    println!("Done expensive 1");

                    __rasync_handle_1.yield_now().await;

                    __rasync_handle_1.sleep(Duration::from_secs(1)).await;

                    let t3 = {
                        let __rasync_handle_2 = __rasync_handle_1.clone();

                        __rasync_handle_1.spawn(async move {
                            println!("Nested task");

                            __rasync_handle_2.sleep(Duration::from_secs(1)).await;

                            __rasync_handle_2.yield_now().await;

                            println!("Nested task completed");
                        })
                    };

                    t3.await;

                    println!("End expensive");
                })
            };

            let t2 = {
                let __rasync_handle_3 = __rasync_handle_0.clone();

                __rasync_handle_0.spawn(async move {
                    println!("Start cheap");

                    __rasync_handle_3.sleep(Duration::from_millis(1)).await;

                    println!("End cheap");
                })
            };

            t1.await;
            t2.await;
        });
    }
}
