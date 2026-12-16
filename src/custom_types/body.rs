use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Body {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Body>),
    Object(HashMap<String, Body>),
}

pub fn infer_value(raw: String) -> Body {
    if raw == "null" {
        Body::Null
    } else if let Ok(b) = raw.parse::<bool>() {
        Body::Bool(b)
    } else if let Ok(n) = raw.parse::<f64>() {
        Body::Number(n)
    } else {
        Body::String(raw)
    }
}
