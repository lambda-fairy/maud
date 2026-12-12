//! Format JSON strings for use in HTML, especially `<script>` tags.
//!
//! This module provides:
//!
//! * A [`Json`] wrapper type which renders its inner value as HTML-safe JSON;
//!
//! * Implementations of [`ToHtml`] for [`serde_json::Value`] and
//!   [`serde_json::value::RawValue`] as convenience.
//!
//! # Behavior
//!
//! In JSON strings (including object keys), the `<`, `>`, and `&` characters
//! are replaced with `\u003c`, `\u003e`, and `\u0026` respectively. This allows
//! embedding in most contexts. Unlike other approaches, the result is still
//! valid JSON and can be parsed as-is.
//!
//! Alternatives not taken:
//!
//! * [WHATWG advice for `<script>` elements][advice-whatwg] suggests replacing
//!   `<` characters with `\x3C`. While this is valid JavaScript, it is not
//!   valid JSON and so breaks JSON-LD and other JSON parsers.
//!
//! * [JSON-LD][advice-json-ld] suggests using HTML entities such as `&lt;` and
//!   `&gt;`. While this is valid in most HTML contexts, it doesn't work inside
//!   `<script>` elements which don't decode HTML entities.
//!
//! [advice-whatwg]:
//!     https://html.spec.whatwg.org/multipage/scripting.html#restrictions-for-contents-of-script-elements
//! [advice-json-ld]:
//!     https://www.w3.org/TR/json-ld/#restrictions-for-contents-of-json-ld-script-elements
//!
//! # Examples
//!
//! Safely passing a value from the server into a script in the page:
//!
//! ```rust
//! use maud::{html, json::Json};
//! let foodstuff = "Candy & cupcakes";
//! let rendered = html! {
//!     script { "console.log(" (Json(foodstuff)) ")" }
//! };
//! assert_eq!(
//!     r#"<script>console.log("Candy \u0026 cupcakes")</script>"#,
//!     rendered.render().into_string(),
//! );
//! ```
//!
//! Embedding JSON-LD content into a page:
//!
//! ```rust
//! use maud::html;
//! let json_ld_value = serde_json::json!({
//!     "@context": "https://schema.org",
//!     "@type": "BlogPosting",
//!     "mainEntityOfPage": { "@type": "WebPage", "@id": "https://example.org/json-ld" },
//!     "headline": "Candy & cupcakes",
//!     "description": "Candy and cupcakes <with sprinkles> are Pinkie Pie's favorite foods.",
//!     "datePublished": "2025-10-19T19:06:03Z",
//!     "keywords": ["candy", "cupcakes", "sprinkles"],
//! });
//! let json_ld_element = html! {
//!     script type="application/ld+json" { (json_ld_value) }
//! }.render().into_string();
//! assert!(
//!     json_ld_element.contains(
//!         r#""description":"Candy and cupcakes \u003cwith sprinkles\u003e "#
//!     ),
//!     "JSON-LD element: {json_ld_element}",
//! )
//! ```

use serde::Serialize;
use serde_json::ser::{CharEscape::AsciiControl, CompactFormatter, Formatter};

use crate::{Context, ToHtml};

/// A wrapper that renders the inner value as HTML-safe JSON.
///
/// Note that [`ToHtml`] is implemented for [`serde_json::Value`] and
/// [`RawValue`](serde_json::value::RawValue). If you already have one of those,
/// you don't need this wrapper, though it will do no harm.
///
/// # Panics
///
/// The `ToHtml` implementation will panic if JSON serialization fails. This can
/// happen if:
///
/// * The underlying `Serialize` implementation decides to fail;
/// * The `Serialize` implementation produces a map with non-string keys.
#[derive(Debug, Clone)]
pub struct Json<T: Serialize>(pub T);

impl<T: Serialize> ToHtml for Json<T> {
    fn append_html_to(&self, context: &mut Context) {
        // SAFETY: We trust `serde_json` to produce UTF-8; see also the
        // commentary in `HtmlSafeJsonFormatter` for why it is UTF-8 safe.
        let mut writer = unsafe { context.buffer.as_mut_vec() };
        let mut serializer =
            serde_json::ser::Serializer::with_formatter(&mut writer, HtmlSafeJsonFormatter);
        self.0
            .serialize(&mut serializer)
            .expect("could not serialize JSON");
    }
}

/// Unlike with general [`Json`] values, this implementation cannot panic, as
/// the data is already JSON-serializable by construction.
impl ToHtml for serde_json::Value {
    fn append_html_to(&self, context: &mut Context) {
        Json(self).append_html_to(context);
    }
}

/// Unlike with general [`Json`] values, this implementation cannot panic, as
/// the data is already JSON-serializable by construction.
impl ToHtml for serde_json::value::RawValue {
    fn append_html_to(&self, context: &mut Context) {
        Json(self).append_html_to(context);
    }
}

struct HtmlSafeJsonFormatter;

impl serde_json::ser::Formatter for HtmlSafeJsonFormatter {
    /// Writes a string fragment to the specified writer.
    ///
    /// It replaces `<`, `>`, and `&` characters with `\u003c`, `\u003e`, and
    /// `\u0026` respectively.
    fn write_string_fragment<W>(&mut self, writer: &mut W, fragment: &str) -> std::io::Result<()>
    where
        W: ?Sized + ::std::io::Write,
    {
        write_escaped_fragment(writer, fragment)
    }

    /// Writes a raw fragment to the specified writer.
    ///
    /// It replaces `<`, `>`, and `&` characters with `\u003c`, `\u003e`, and
    /// `\u0026` Unicode escape sequences respectively.
    ///
    /// This scans the entire JSON fragment, not just the strings; however,
    /// since `RawValue` is guaranteed to be valid, and the three characters
    /// only appear in strings, this is still correct.
    fn write_raw_fragment<W>(&mut self, writer: &mut W, fragment: &str) -> std::io::Result<()>
    where
        W: ?Sized + std::io::Write,
    {
        write_escaped_fragment(writer, fragment)
    }
}

/// Writes a JSON fragment to the specified writer.
///
/// It replaces `<`, `>`, and `&` characters with `\u003c`, `\u003e`, and
/// `\u0026` Unicode escape sequences respectively.
fn write_escaped_fragment<W>(writer: &mut W, fragment: &str) -> std::io::Result<()>
where
    W: ?Sized + std::io::Write,
{
    let mut offset = 0;
    for (index, byte) in fragment.bytes().enumerate() {
        if matches!(byte, b'<' | b'>' | b'&') {
            writer.write_all(&fragment.as_bytes()[offset..index])?;
            CompactFormatter.write_char_escape(writer, AsciiControl(byte))?;
            offset = index + 1;
        }
    }
    writer.write_all(&fragment.as_bytes()[offset..])?;

    Ok(())
}
