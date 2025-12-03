use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct AcceptHandler;

impl Handler for AcceptHandler {
    fn handle(&self, request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        let accept = request.headers
            .get("accept")
            .map(|s| s.as_str())
            .unwrap_or("*/*");
        
        let host = request.headers
            .get("host")
            .map(|s| s.as_str())
            .unwrap_or("unknown");
        
        let content_type = request.headers
            .get("content-type")
            .map(|s| s.as_str())
            .unwrap_or("none");
        
        let response_body = format!(
            "Request Details:\n\n\
             Host: {}\n\
             Accept: {}\n\
             Content-Type: {}\n",
            host, accept, content_type
        );
        
        crate::http::build_response(StatusCode::Ok, &response_body)
    }
}
