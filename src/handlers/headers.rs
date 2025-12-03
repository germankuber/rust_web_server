use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct HeadersHandler;

impl Handler for HeadersHandler {
    fn handle(&self, request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        let mut response_body = String::from("HTTP Headers:\n\n");
        
        if request.headers.is_empty() {
            response_body.push_str("No headers found");
        } else {
            for (key, value) in &request.headers {
                response_body.push_str(&format!("{}: {}\n", key, value));
            }
        }
        
        crate::http::build_response(StatusCode::Ok, &response_body)
    }
}
