use rasync::{ block_on, tests::page_title };

fn main() {
    let args: Vec<String> = std::env::args().collect();

    block_on(async {
        let url = &args[1];
        match page_title(url).await {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
    })
}
