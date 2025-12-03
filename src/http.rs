use derive_builder::Builder;

#[derive(Builder, Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
}

#[derive(Builder, Debug)]
pub struct HttpResponse {
    pub status_code: u16,
    pub status_text: String,
    pub body: String,
}

pub fn parse_request(request_string: &str) -> HttpRequest {
    let parts: Vec<&str> = request_string.split(' ').collect();
    
    if parts.len() >= 3 {
        HttpRequestBuilder::default()
            .method(parts[0].to_string())
            .path(parts[1].to_string())
            .version(parts[2].to_string())
            .build()
            .unwrap()
    } else {
        HttpRequestBuilder::default()
            .method(String::from("UNKNOWN"))
            .path(String::from("/"))
            .version(String::from("HTTP/1.1"))
            .build()
            .unwrap()
    }
}

pub fn build_response(code: u16, body: &str) -> HttpResponse {
    let status_text = match code {
        200 => "OK",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Unknown",
    };
    
    HttpResponseBuilder::default()
        .status_code(code)
        .status_text(status_text.to_string())
        .body(body.to_string())
        .build()
        .unwrap()
}

pub fn response_to_string(response: &HttpResponse) -> String {
    let content_length = response.body.len();
    format!(
        "HTTP/1.1 {} {}\r\n\
         Content-Type: text/plain\r\n\
         Content-Length: {}\r\n\
         \r\n\
         {}",
        response.status_code,
        response.status_text,
        content_length,
        response.body
    )
}
