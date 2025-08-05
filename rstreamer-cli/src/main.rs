use api::{ingest_stream, get_system_resource, load_config};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && args[1] == "resource" {
        println!("{}", get_system_resource());
    } else if args.len() > 2 && args[1] == "config" {
        match load_config(&args[2]) {
            Ok(cfg) => println!("{:#?}", cfg),
            Err(e) => eprintln!("ERROR: {}", e),
        }
    } else {
        let url = if args.len() > 1 {
            &args[1]
        } else {
            "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8"
        };
        match ingest_stream(url) {
            Ok(content) => println!("{}", content),
            Err(e) => eprintln!("ERROR: {}", e),
        }
    }
}
