use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct AboutHandler;

impl Handler for AboutHandler {
    fn handle(&self, _request: &HttpRequest) -> HttpResponse {
        crate::http::build_response(StatusCode::Ok, "This is the about page")
    }
}
