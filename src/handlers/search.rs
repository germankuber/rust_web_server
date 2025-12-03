use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct SearchHandler;

impl Handler for SearchHandler {
    fn handle(&self, request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        if let Some(query) = request.query_params.get("q") {
            crate::http::build_response(StatusCode::Ok, &format!("You searched for: {}", query))
        } else {
            crate::http::build_response(StatusCode::Ok, "No search query provided")
        }
    }
}

