use derive_builder::Builder;
use std::collections::HashMap;

#[derive(Builder, Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub version: String,
    pub query_params: HashMap<String, String>,
    pub headers: HashMap<String, String>,
}

pub struct UrlParts {
    pub path: String,
    pub query_params: HashMap<String, String>,
}

impl UrlParts {
    pub fn new(full_path: &str) -> Self {
        let (path, query_params) = if let Some(index) = full_path.find('?') {
            let (path, query_string) = full_path.split_at(index);
            let query_string = &query_string[1..]; // Skip '?'
            
            let params: HashMap<String, String> = query_string
                .split('&')
                .filter_map(|pair| {
                    let mut split = pair.split('=');
                    let key = split.next()?;
                    let value = split.next()?;
                    Some((key.to_string(), Self::decode_url_component(value)))
                })
                .collect();
            
            (path.to_string(), params)
        } else {
            (full_path.to_string(), HashMap::new())
        };

        UrlParts {
            path,
            query_params,
        }
    }

    fn decode_url_component(component: &str) -> String {
        let mut decoded = String::with_capacity(component.len());
        let mut chars = component.chars();
        
        while let Some(c) = chars.next() {
            if c == '%' {
                // Try to read two hex digits
                let hex_str: String = chars.clone().take(2).collect();
                if hex_str.len() == 2 {
                    if let Ok(byte) = u8::from_str_radix(&hex_str, 16) {
                        decoded.push(byte as char);
                        // Consume the two hex characters from the iterator
                        chars.next();
                        chars.next();
                        continue;
                    }
                }
                decoded.push('%'); // If invalid hex, keep '%'
            } else if c == '+' {
                decoded.push(' ');
            } else {
                decoded.push(c);
            }
        }
        decoded
    }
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

pub fn parse_request(request_lines: &[String]) -> anyhow::Result<HttpRequest> {
    if request_lines.is_empty() {
        return Err(anyhow::anyhow!("Empty request"));
    }

    let request_line = &request_lines[0];
    let parts: Vec<&str> = request_line.split(' ').collect();
    
    if parts.len() < 3 {
        return Err(anyhow::anyhow!("Invalid request format: expected 3 parts, got {}", parts.len()));
    }

    let full_path = parts[1];
    let url_parts = UrlParts::new(full_path);

    let mut headers = HashMap::new();
    for line in request_lines.iter().skip(1) {
        if let Some(pos) = line.find(':') {
            let key = line[..pos].trim().to_lowercase();
            let value = line[pos + 1..].trim().to_string();
            headers.insert(key, value);
        }
    }

    HttpRequestBuilder::default()
        .method(parts[0].to_string())
        .path(url_parts.path)
        .version(parts[2].to_string())
        .query_params(url_parts.query_params)
        .headers(headers)
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build request: {}", e))
}

pub fn build_response(status: StatusCode, body: &str) -> anyhow::Result<HttpResponse> {
    HttpResponseBuilder::default()
        .status_code(status.code())
        .status_text(status.text().to_string())
        .body(body.to_string())
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build response: {}", e))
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
