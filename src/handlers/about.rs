use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;
use std::thread;
use std::time::Duration;

pub struct AboutHandler;

impl Handler for AboutHandler {
    fn handle(&self, _request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        thread::sleep(Duration::from_secs(5));
        crate::http::build_response(StatusCode::Ok, "This is the about page")
    }
}
