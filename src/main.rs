use rasync::runtime::Runtime;

fn main() {
    let rt = Runtime::new();
    let handle = rt.handle();

    println!("start");
    let res = rt.block_on(async move {
        let handle1 = handle.spawn(async {
            println!("gi");
            42
        });

        let ans = handle1.await;
        println!("{ans}");
        ans
    });

    println!("end : {res}");
}
