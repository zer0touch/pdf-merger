use lopdf::Document;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let doc = Document::load(&args[1]).unwrap();
    let catalog = doc.catalog().unwrap();
    println!("Catalog: {:?}", catalog);
}
