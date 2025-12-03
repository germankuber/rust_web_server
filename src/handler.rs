use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use crate::http::{parse_request, build_response, response_to_string};

pub fn handle_connection(mut stream: TcpStream) {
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
        
        let response = match parsed_request.path.as_str() {
            "/" => build_response(200, "Welcome to the home page!"),
            "/about" => build_response(200, "This is the about page"),
            "/contact" => build_response(200, "Contact us at contact@example.com"),
            _ => build_response(404, "404 - Page not found"),
        };
        
        let response_string = response_to_string(&response);
        stream.write_all(response_string.as_bytes()).unwrap();
    }
    println!("Response sent");
}
