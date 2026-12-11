#![cfg(feature = "json")]

use maud::{html, json::Json};
use serde_json::{Value, json};

#[test]
fn render_value_escape_significant_chars() {
    let value = json!("<Fish & Chips>");
    let expected = "\"\\u003cFish \\u0026 Chips\\u003e\"";
    let observed = html! { (value) }.render().into_string();
    assert_eq!(expected, observed);
}

#[test]
fn render_value_parse_escaped_chars() {
    let value = json!("<Fish & Chips>");
    let value_ref = &value;
    let rendered = html! { (value_ref) }.render().into_string();
    let parsed: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(value, parsed);
}

#[derive(serde::Serialize)]
struct Name<'a>(&'a str);

#[test]
fn render_wrapper_escape_significant_chars() {
    let name = Name("<Fish & Chips>");
    let name_ref = &name;
    let expected = "\"\\u003cFish \\u0026 Chips\\u003e\"";
    let observed = html! { (Json(name_ref)) }.render().into_string();
    assert_eq!(expected, observed);
}

#[test]
fn render_wrapper_parse_escaped_chars() {
    let name = Name("<Fish & Chips>");
    let name_ref = &name;
    let rendered = html! { (Json(name_ref)) }.render().into_string();
    let parsed: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(name.0, parsed);
}
