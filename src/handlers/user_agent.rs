use crate::http::{HttpRequest, HttpResponse, StatusCode};
use crate::router::Handler;

pub struct UserAgentHandler;

impl Handler for UserAgentHandler {
    fn handle(&self, request: &HttpRequest) -> anyhow::Result<HttpResponse> {
        let user_agent = request.headers
            .get("user-agent")
            .map(|s| s.as_str())
            .unwrap_or("Unknown");
        
        let response_body = if user_agent.contains("MyCustomBot") {
            format!("Hello Bot! Your User-Agent is: {}", user_agent)
        } else if user_agent.contains("curl") {
            format!("Hello curl user! Your User-Agent is: {}", user_agent)
        } else {
            format!("Your User-Agent is: {}", user_agent)
        };
        
        crate::http::build_response(StatusCode::Ok, &response_body)
    }
}
