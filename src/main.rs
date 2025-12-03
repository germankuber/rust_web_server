mod http;
mod handler;
mod handlers;
mod router;

use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use router::Router;
use handlers::{home::HomeHandler, about::AboutHandler, contact::ContactHandler, search::SearchHandler};

fn main() {
    let listener = match TcpListener::bind("127.0.0.1:8080") {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("Error binding to port: {}", e);
            return;
        }
    };

    let mut router = Router::new();
    router.register("/", HomeHandler);
    router.register("/about", AboutHandler);
    router.register("/contact", ContactHandler);
    router.register("/search", SearchHandler);
    
    let router = Arc::new(router);

    println!("Server listening on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let router = Arc::clone(&router);
                thread::spawn(move || {
                    handler::handle_connection(stream, router);
                });
            }
            Err(e) => {
                eprintln!("Error accepting connection: {}", e);
            }
        }
    }
}
