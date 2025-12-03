mod http;
mod handler;
mod handlers;
mod router;

use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use log::{info, error};
use router::Router;
use handlers::{
    home::HomeHandler, 
    about::AboutHandler, 
    contact::ContactHandler, 
    search::SearchHandler,
    user_agent::UserAgentHandler,
    headers::HeadersHandler,
    accept::AcceptHandler
};

fn main() {
    env_logger::init();

    let listener = match TcpListener::bind("127.0.0.1:8080") {
        Ok(listener) => listener,
        Err(e) => {
            error!("Failed to bind to 127.0.0.1:8080: {}", e);
            error!("Please make sure the port is not already in use.");
            std::process::exit(1);
        }
    };

    let mut router = Router::new();
    router.register("/", HomeHandler);
    router.register("/about", AboutHandler);
    router.register("/contact", ContactHandler);
    router.register("/search", SearchHandler);
    router.register("/user-agent", UserAgentHandler);
    router.register("/headers", HeadersHandler);
    router.register("/accept", AcceptHandler);
    
    let router = Arc::new(router);

    info!("Server listening on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let router = Arc::clone(&router);
                thread::spawn(move || {
                    if let Err(e) = handler::handle_connection(stream, router) {
                        error!("Error handling connection: {}", e);
                    }
                });
            }
            Err(e) => {
                error!("Error accepting connection: {}", e);
            }
        }
    }
}
