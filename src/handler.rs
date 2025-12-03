use crate::http::{StatusCode, build_response, parse_request, response_to_string};
use crate::router::Router;
use log::{debug, error, info};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::Arc;

pub fn handle_connection(mut stream: TcpStream, router: Arc<Router>) -> anyhow::Result<()> {
    info!("New connection established");

    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap_or_default())
        .take_while(|line| !line.is_empty())
        .collect();

    debug!("Request: {:#?}", http_request);

    match parse_request(&http_request) {
        Ok(parsed_request) => {
            info!(
                "Method: {}, Path: {}, Version: {}",
                parsed_request.method, parsed_request.path, parsed_request.version
            );
            debug!("Headers: {:?}", parsed_request.headers);

            let response = router.handle_request(&parsed_request)?;
            let response_string = response_to_string(&response);
            stream.write_all(response_string.as_bytes())?;
        }
        Err(e) => {
            error!("Failed to parse request: {}", e);
            let error_response = build_response(
                StatusCode::InternalServerError,
                "500 - Internal Server Error",
            )?;
            let response_string = response_to_string(&error_response);
            stream.write_all(response_string.as_bytes())?;
        }
    }

    info!("Response sent");
    Ok(())
}
