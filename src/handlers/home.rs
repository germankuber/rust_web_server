use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct HomeHandler;

impl Handler for HomeHandler {
    fn handle(&self, _request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        crate::http::build_response(StatusCode::Ok, "Welcome to the home page!")
    }
}
