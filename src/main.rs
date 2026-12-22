use rasync::{ block_on, spawn };

fn main() {
    block_on(async {
        let task_a = spawn(async { 10 });

        let task_b = spawn(async { 20 });

        // let result_a = task_a.await;
        // let result_b = task_b.await;
    });
}
