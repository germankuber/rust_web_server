use std::collections::HashMap;
use crate::http::{HttpRequest, HttpResponse, StatusCode};

pub trait Handler: Send + Sync {
    fn handle(&self, request: &HttpRequest) -> anyhow::Result<HttpResponse>;
}

pub struct Router {
    routes: HashMap<String, Box<dyn Handler>>,
}

impl Router {
    pub fn new() -> Router {
        Router {
            routes: HashMap::new(),
        }
    }

    pub fn register<H: Handler + 'static>(&mut self, path: &str, handler: H) {
        self.routes.insert(path.to_string(), Box::new(handler));
    }

    pub fn handle_request(&self, request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        match self.routes.get(&request.path) {
            Some(handler) => handler.handle(request),
            None => crate::http::build_response(StatusCode::NotFound, "404 - Page not found"),
        }
    }
}
