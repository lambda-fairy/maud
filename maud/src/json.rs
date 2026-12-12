//! Format JSON strings for use in HTML, especially `<script>` tags.
//!
//! This module provides a [`Json`] wrapper type which renders its inner value
//! as HTML-safe JSON, and an implementation of [`ToHtml`] for
//! [`serde_json::Value`] as a convenience.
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

use crate::ToHtml;

/// A wrapper that renders the inner value as HTML-safe JSON.
///
/// Note that [`ToHtml`] is implemented for [`serde_json::Value`]. If you
/// already have one of those, you don't need this wrapper, though it will do no
/// harm.
#[derive(Debug, Clone)]
pub struct Json<T: Serialize>(pub T);

impl<T: Serialize> ToHtml for Json<T> {
    fn append_html_to(&self, context: &mut crate::Context) {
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

/// Implement [`ToHtml`] for [`serde_json::Value`] directly.
///
/// Implementing for [`T: Serialize`][`Serialize`] is not possible because it's
/// too broad; [`ToHtml`] is already implemented for several types that also
/// have [`Serialize`] implementations. The [`Json`] wrapper type is available
/// as a workaround.
impl ToHtml for serde_json::Value {
    /// Appends an HTML-safe JSON representation of `self` to the given context.
    ///
    /// # Panics
    ///
    /// Panics if the JSON value cannot be serialized. `serde_json` says:
    ///
    /// > Serialization can fail if `T`’s implementation of `Serialize` decides
    /// > to fail, or if `T` contains a map with non-string keys.
    ///
    fn append_html_to(&self, context: &mut crate::Context) {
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
        use serde_json::ser::CharEscape::AsciiControl;

        let mut offset = 0;
        for (index, byte) in fragment.bytes().enumerate() {
            if matches!(byte, b'<' | b'>' | b'&') {
                writer.write_all(&fragment.as_bytes()[offset..index])?;
                self.write_char_escape(writer, AsciiControl(byte))?;
                offset = index + 1;
            }
        }
        writer.write_all(&fragment.as_bytes()[offset..])?;

        Ok(())
    }
}
