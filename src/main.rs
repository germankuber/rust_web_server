use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn main() {
    let listener = match TcpListener::bind("127.0.0.1:8080") {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("Error binding to port: {}", e);
            return;
        }
    };

    println!("Server listening on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("New connection established");
                
                let buf_reader = BufReader::new(&stream);
                let http_request: Vec<_> = buf_reader
                    .lines()
                    .map(|result| result.unwrap())
                    .take_while(|line| !line.is_empty())
                    .collect();
                
                println!("Request: {:#?}", http_request);
                
                let body = "Hello from Rust server";
                let content_length = body.len();
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                    content_length, body
                );
                
                stream.write_all(response.as_bytes()).unwrap();
                println!("Response sent");
            }
            Err(e) => {
                eprintln!("Error accepting connection: {}", e);
            }
        }
    }
}
