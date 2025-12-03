use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::Arc;
use crate::http::{parse_request, response_to_string};
use crate::router::Router;

pub fn handle_connection(mut stream: TcpStream, router: Arc<Router>) {
    println!("New connection established");
    
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();
    
    println!("Request: {:#?}", http_request);
    
    if let Some(request_line) = http_request.first() {
        let parsed_request = parse_request(request_line);
        println!("Method: {}, Path: {}, Version: {}", 
                 parsed_request.method, parsed_request.path, parsed_request.version);
        
        let response = router.handle_request(&parsed_request);
        
        let response_string = response_to_string(&response);
        stream.write_all(response_string.as_bytes()).unwrap();
    }
    println!("Response sent");
}
