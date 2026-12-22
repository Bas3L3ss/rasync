use rasync::block_on;

fn main() {
    let result1 = block_on(async {
        println!("Task A started");
        10
    });

    let result2 = block_on(async {
        println!("Task B started");
        20
    });

    println!("Results: {result1}, {result2}");
}
