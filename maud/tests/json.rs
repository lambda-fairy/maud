#![cfg(feature = "json")]

use maud::{html, json::Json};
use serde_json::{Value, json, value::RawValue};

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

#[test]
fn render_raw_value_escape_significant_chars() {
    let value = serde_json::value::to_raw_value(&json!("<Fish & Chips>")).unwrap();
    let expected = "\"\\u003cFish \\u0026 Chips\\u003e\"";
    let observed = html! { (&*value) }.render().into_string();
    assert_eq!(expected, observed);
}

#[test]
fn render_raw_value_parse_escaped_chars() {
    let value = serde_json::value::to_raw_value(&json!("<Fish & Chips>")).unwrap();
    let rendered = html! { (&*value) }.render().into_string();
    let parsed: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(json!("<Fish & Chips>"), parsed);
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

#[derive(serde::Serialize)]
struct RawName<'a> {
    name: &'a RawValue,
}

#[test]
fn render_wrapper_with_raw_value_escape_significant_chars() {
    let name = serde_json::value::to_raw_value(&json!("<Fish & Chips>")).unwrap();
    let value = RawName { name: &name };
    let expected = r#"{"name":"\u003cFish \u0026 Chips\u003e"}"#;
    let observed = html! { (Json(&value)) }.render().into_string();
    assert_eq!(expected, observed);
}

#[test]
fn render_wrapper_with_raw_value_parse_escaped_chars() {
    let name = serde_json::value::to_raw_value(&json!("<Fish & Chips>")).unwrap();
    let value = RawName { name: &name };
    let rendered = html! { (Json(&value)) }.render().into_string();
    let parsed: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(json!({"name": "<Fish & Chips>"}), parsed);
}
