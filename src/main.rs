use rasync::main;

#[main]
async fn main() {
    let handle1 = spawn!(async {
        println!("gi");
        42
    });

    let ans = handle1.await;
    println!("{ans}");
}
