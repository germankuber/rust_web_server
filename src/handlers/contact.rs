use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct ContactHandler;

impl Handler for ContactHandler {
    fn handle(&self, _request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        crate::http::build_response(StatusCode::Ok, "Contact us at contact@example.com")
    }
}
