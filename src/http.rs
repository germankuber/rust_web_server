use derive_builder::Builder;

#[derive(Builder, Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
}

pub enum StatusCode {
    Ok,
    NotFound,
    InternalServerError,
}

impl StatusCode {
    pub fn code(&self) -> u16 {
        match self {
            StatusCode::Ok => 200,
            StatusCode::NotFound => 404,
            StatusCode::InternalServerError => 500,
        }
    }

    pub fn text(&self) -> &str {
        match self {
            StatusCode::Ok => "OK",
            StatusCode::NotFound => "Not Found",
            StatusCode::InternalServerError => "Internal Server Error",
        }
    }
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

pub fn build_response(status: StatusCode, body: &str) -> HttpResponse {
    HttpResponseBuilder::default()
        .status_code(status.code())
        .status_text(status.text().to_string())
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
