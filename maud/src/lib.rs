#![no_std]

//! A macro for writing HTML templates.
//!
//! This documentation only describes the runtime API. For a general
//! guide, check out the [book] instead.
//!
//! [book]: https://maud.lambda.xyz/

#![doc(html_root_url = "https://docs.rs/maud/0.28.0")]

extern crate alloc;

use alloc::{borrow::Cow, boxed::Box, string::String};
use core::fmt::{self, Arguments, Display, Write};

/// Constructs an [`Html`] value using Maud syntax.
///
/// See the [book] for a general guide on using this macro.
///
/// [book]: https://maud.lambda.xyz/
///
/// # Examples
///
/// Simple example:
///
/// ```
/// use maud::html;
///
/// let name = "Lyra";
/// let template = html! {
///     p { "Hi, " (name) "!" }
/// };
/// assert_eq!(template.into_string(), "<p>Hi, Lyra!</p>");
/// ```
///
/// If there is no dynamic content in the template, the result is `const`:
///
/// ```
/// use maud::{Html, html};
///
/// const ANALYTICS: Html = html! {
///     script { "startAnalytics();" }
/// };
/// assert_eq!(ANALYTICS.into_string(), "<script>startAnalytics();</script>");
/// ```
pub use maud_macros::html;

/// Constructs an [`HtmlLazy`] fragment using Maud syntax.
///
/// Unlike [`html!`], this macro defers rendering until the fragment is appended
/// to an [`Output`]. It writes directly into the output buffer instead of
/// allocating an intermediate `String`. This can avoid repeated allocations
/// when composing many nested templates.
///
/// # Example
///
/// ```
/// use maud::{html, html_lazy};
///
/// let item = html_lazy! { li { "Lyra Heartstrings" } };
/// let list = html! {
///     ul {
///         (item)
///         (html_lazy! { li { "Sweetie Drops" } })
///     }
/// };
/// assert_eq!(
///     list.into_string(),
///     "<ul><li>Lyra Heartstrings</li><li>Sweetie Drops</li></ul>",
/// );
/// ```
pub use maud_macros::html_lazy;

mod escape;

#[cfg(feature = "json")]
extern crate std;

#[cfg(feature = "json")]
pub mod json;

/// Captures rendered HTML output.
///
/// This wraps a `String` buffer and ensures that data written to it is HTML
/// escaped.
///
/// There's no public way to create an `Output` directly. Instead, use the
/// [`html!`] macro, which creates one internally.
pub struct Output {
    buffer: String,
}

impl Output {
    /// Appends a value to the `Output`, escaping it for HTML.
    pub fn push(&mut self, value: impl ToHtml) {
        value.append_html_to(self);
    }

    /// Appends a string to the `Output`, escaping it for HTML.
    ///
    /// This is private as users can call [`Output::push`] instead.
    fn push_text(&mut self, s: &str) {
        escape::escape_to_string(s, &mut self.buffer);
    }

    /// Appends a string to the `Output` without escaping it.
    ///
    /// It's recommended to add an `// XSS-SAFETY:` comment that explains why
    /// the string is safe to insert without escaping.
    ///
    /// # Example
    ///
    /// ```
    /// use maud::Output;
    ///
    /// fn hello(output: &mut Output) {
    ///     // XSS-SAFETY: This string is hardcoded and does not contain any user input.
    ///     output.push_already_escaped("<p>Hello, Pinkie Pie.</p>");
    /// }
    /// ```
    pub fn push_already_escaped(&mut self, s: &str) {
        self.buffer.push_str(s);
    }
}

impl fmt::Write for Output {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push_text(s);
        Ok(())
    }
}

/// Represents a type that can be rendered to HTML.
///
/// # Example
///
/// ```rust
/// use maud::{Output, ToHtml, html};
///
/// /// Provides a shorthand for linking to a CSS stylesheet.
/// pub struct Stylesheet(&'static str);
///
/// impl ToHtml for Stylesheet {
///     fn append_html_to(&self, output: &mut Output) {
///         output.push(html! {
///             link rel="stylesheet" type="text/css" href=(self.0);
///         });
///     }
/// }
/// ```
pub trait ToHtml {
    /// Appends an HTML representation of `self` to the given buffer.
    fn append_html_to(&self, output: &mut Output);

    /// Renders `self` to HTML.
    fn to_html(&self) -> Html {
        let mut output = Output {
            buffer: String::new(),
        };
        self.append_html_to(&mut output);
        // XSS-SAFETY: `Output` ensures that all data written to it is escaped for HTML.
        Html::from_already_escaped(output.buffer)
    }

    /// Renders `self` to HTML, reusing the storage from the given buffer.
    ///
    /// Any existing data in the buffer is discarded; only the capacity is
    /// preserved. This is useful for reusing a buffer across multiple
    /// renderings to reduce allocations.
    ///
    /// **This is a niche method.** If you don't need the flexibility, use
    /// [`ToHtml::to_html`] instead.
    fn to_html_with_buffer(&self, mut buffer: String) -> Html {
        buffer.clear();
        let mut output = Output { buffer };
        self.append_html_to(&mut output);
        // XSS-SAFETY: `Output` ensures that all data written to it is escaped for HTML.
        Html::from_already_escaped(output.buffer)
    }
}

impl ToHtml for str {
    fn append_html_to(&self, output: &mut Output) {
        output.push_text(self);
    }
}

impl ToHtml for String {
    fn append_html_to(&self, output: &mut Output) {
        output.push_text(self);
    }
}

impl ToHtml for Cow<'_, str> {
    fn append_html_to(&self, output: &mut Output) {
        output.push_text(self);
    }
}

impl ToHtml for Arguments<'_> {
    fn append_html_to(&self, output: &mut Output) {
        let _ = output.write_fmt(*self);
    }
}

impl<T: ToHtml + ?Sized> ToHtml for &T {
    fn append_html_to(&self, output: &mut Output) {
        T::append_html_to(self, output);
    }
}

impl<T: ToHtml + ?Sized> ToHtml for &mut T {
    fn append_html_to(&self, output: &mut Output) {
        T::append_html_to(self, output);
    }
}

impl<T: ToHtml + ?Sized> ToHtml for Box<T> {
    fn append_html_to(&self, output: &mut Output) {
        T::append_html_to(self, output);
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<T: ToHtml + ?Sized> ToHtml for alloc::sync::Arc<T> {
    fn append_html_to(&self, output: &mut Output) {
        T::append_html_to(self, output);
    }
}

macro_rules! impl_to_html_with_display {
    ($($ty:ty)*) => {
        $(
            impl ToHtml for $ty {
                fn append_html_to(&self, output: &mut Output) {
                    format_args!("{self}").append_html_to(output);
                }
            }
        )*
    };
}

impl_to_html_with_display! {
    char f32 f64
}

macro_rules! impl_to_html_with_itoa {
    ($($ty:ty)*) => {
        $(
            impl ToHtml for $ty {
                fn append_html_to(&self, output: &mut Output) {
                    // XSS-SAFETY: `itoa` is guaranteed to produce ASCII digits
                    // and hyphens which do not need escaping.
                    output.push_already_escaped(itoa::Buffer::new().format(*self));
                }
            }
        )*
    };
}

impl_to_html_with_itoa! {
    i8 i16 i32 i64 i128 isize
    u8 u16 u32 u64 u128 usize
}

/// Renders a value using its [`Display`] impl.
///
/// # Example
///
/// ```rust
/// use maud::{ToHtml, html};
/// use std::net::Ipv4Addr;
///
/// let ip_address = Ipv4Addr::new(127, 0, 0, 1);
///
/// let html = html! {
///     "My IP address is: "
///     (maud::display(ip_address))
/// };
///
/// assert_eq!(html.into_string(), "My IP address is: 127.0.0.1");
/// ```
pub fn display(value: impl Display) -> impl ToHtml {
    struct DisplayWrapper<T>(T);

    impl<T: Display> ToHtml for DisplayWrapper<T> {
        fn append_html_to(&self, output: &mut Output) {
            format_args!("{0}", self.0).append_html_to(output);
        }
    }

    DisplayWrapper(value)
}

/// A block of rendered HTML.
#[derive(Debug, Clone)]
pub struct Html {
    inner: Cow<'static, str>,
}

impl ToHtml for Html {
    fn append_html_to(&self, output: &mut Output) {
        // XSS-SAFETY: `Html` already contains valid HTML.
        output.push_already_escaped(self.inner.as_ref());
    }
}

/// Legacy alias for [`Html`].
#[deprecated(note = "Use `Html` instead")]
pub type Markup = Html;

impl Html {
    /// Creates a new `Html` from a constant string that is already escaped.
    ///
    /// (While it's possible to use this function with a non-constant leaked
    /// string, it's not recommended. Use [`Html::from_already_escaped`]
    /// instead.)
    ///
    /// # Example
    ///
    /// ```
    /// use maud::Html;
    /// let html = Html::from_already_escaped_const("<script>myAnalytics();</script>");
    /// ```
    pub const fn from_already_escaped_const(s: &'static str) -> Self {
        Html {
            inner: Cow::Borrowed(s),
        }
    }

    /// Creates a new `Html` from a string that is already escaped.
    ///
    /// It's recommended to add an `// XSS-SAFETY:` comment that explains why
    /// the string is safe to insert without escaping.
    ///
    /// # Example
    ///
    /// ```
    /// use maud::Html;
    ///
    /// fn render_markdown(s: &str) -> String { s.into() }
    ///
    /// let admin_blog_post = "# Hello, world!";
    /// // XSS-SAFETY: The Markdown is written by a trusted admin and is not user input.
    /// let html = Html::from_already_escaped(render_markdown(admin_blog_post));
    /// ```
    pub fn from_already_escaped(s: String) -> Self {
        Html {
            inner: Cow::Owned(s),
        }
    }

    /// Converts the inner value to a string.
    pub fn into_string(self) -> String {
        self.inner.into()
    }
}

impl From<Html> for String {
    fn from(value: Html) -> String {
        value.into_string()
    }
}

impl Default for Html {
    fn default() -> Self {
        Self {
            inner: Cow::Borrowed(""),
        }
    }
}

/// The literal string `<!DOCTYPE html>`.
///
/// # Example
///
/// A minimal web page:
///
/// ```rust
/// use maud::{DOCTYPE, html};
///
/// let markup = html! {
///     (DOCTYPE)
///     html {
///         head {
///             meta charset="utf-8";
///             title { "Test page" }
///         }
///         body {
///             p { "Hello, world!" }
///         }
///     }
/// };
/// ```
pub const DOCTYPE: Html = Html::from_already_escaped_const("<!DOCTYPE html>");

/// Represents an HTML fragment that hasn't been rendered yet.
pub struct HtmlLazy<F> {
    action: F,
}

impl<F: Fn(&mut Output)> ToHtml for HtmlLazy<F> {
    fn append_html_to(&self, output: &mut Output) {
        (self.action)(output);
    }
}

#[cfg(feature = "rocket")]
mod rocket_support {
    extern crate std;

    use crate::Html;
    use rocket::{
        http::ContentType,
        request::Request,
        response::{Responder, Response},
    };
    use std::io::Cursor;

    impl Responder<'_, 'static> for Html {
        fn respond_to(self, _: &Request) -> rocket::response::Result<'static> {
            let body = self.into_string();
            Response::build()
                .header(ContentType::HTML)
                .sized_body(body.len(), Cursor::new(body))
                .ok()
        }
    }
}

#[cfg(feature = "actix-web")]
mod actix_support {
    use crate::Html;
    use actix_web_dep::{HttpRequest, HttpResponse, Responder, http::header};
    use alloc::string::String;

    impl Responder for Html {
        type Body = String;

        fn respond_to(self, _req: &HttpRequest) -> HttpResponse<Self::Body> {
            HttpResponse::Ok()
                .content_type(header::ContentType::html())
                .message_body(self.into_string())
                .unwrap()
        }
    }
}

#[cfg(feature = "poem")]
mod poem_support {
    use crate::Html;
    use poem::{IntoResponse, Response};

    impl IntoResponse for Html {
        fn into_response(self) -> Response {
            poem::web::Html(self.into_string()).into_response()
        }
    }
}

#[cfg(feature = "axum")]
mod axum_support {
    use crate::Html;
    use axum_core::response::{IntoResponse, Response};
    use http::{HeaderValue, header};

    impl IntoResponse for Html {
        fn into_response(self) -> Response {
            let headers = [(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            )];
            (headers, self.into_string()).into_response()
        }
    }
}

#[cfg(feature = "warp")]
mod warp_support {
    use crate::Html;
    use warp::reply::{self, Reply, Response};

    impl Reply for Html {
        fn into_response(self) -> Response {
            reply::html(self.into_string()).into_response()
        }
    }
}

#[cfg(feature = "submillisecond")]
mod submillisecond_support {
    use crate::Html;
    use submillisecond::{
        http::{HeaderMap, HeaderValue, header},
        response::{IntoResponse, Response},
    };

    impl IntoResponse for Html {
        fn into_response(self) -> Response {
            let mut headers = HeaderMap::new();
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            );
            (headers, self.into_string()).into_response()
        }
    }
}

#[cfg(feature = "salvo")]
mod salvo_support {
    use crate::Html;
    use http::{HeaderValue, header::CONTENT_TYPE};
    use salvo_core::{http::Response, writing::Scribe};

    impl Scribe for Html {
        fn render(self, res: &mut Response) {
            let _ = res.headers.insert(
                CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            );
            let _ = res.write_body(self.into_string());
        }
    }
}

#[doc(hidden)]
pub mod macro_private {
    use crate::{Html, HtmlLazy, Output, ToHtml, display};
    use alloc::string::String;
    use core::fmt::Display;

    pub fn output_new(capacity: usize) -> Output {
        Output {
            buffer: String::with_capacity(capacity),
        }
    }

    pub fn output_finish(output: Output) -> Html {
        // XSS-SAFETY: `Output` ensures that all data written to it is escaped for HTML.
        Html::from_already_escaped(output.buffer)
    }

    pub fn html_lazy_new<F: Fn(&mut Output)>(action: F) -> HtmlLazy<F> {
        HtmlLazy { action }
    }

    #[doc(hidden)]
    #[macro_export]
    macro_rules! render_to {
        ($x:expr, $buffer:expr) => {{
            use $crate::macro_private::*;
            match ChooseToHtmlOrDisplay($x) {
                x => (&&x)
                    .implements_to_html_or_display()
                    .render_to(x.0, $buffer),
            }
        }};
    }

    pub use render_to;

    pub struct ChooseToHtmlOrDisplay<T>(pub T);

    pub struct ViaRenderTag;
    pub struct ViaDisplayTag;

    pub trait ViaRender {
        fn implements_to_html_or_display(&self) -> ViaRenderTag {
            ViaRenderTag
        }
    }
    pub trait ViaDisplay {
        fn implements_to_html_or_display(&self) -> ViaDisplayTag {
            ViaDisplayTag
        }
    }

    impl<T: ToHtml> ViaRender for &ChooseToHtmlOrDisplay<T> {}
    impl<T: Display> ViaDisplay for ChooseToHtmlOrDisplay<T> {}

    impl ViaRenderTag {
        pub fn render_to<T: ToHtml + ?Sized>(self, value: &T, output: &mut Output) {
            value.append_html_to(output);
        }
    }

    impl ViaDisplayTag {
        pub fn render_to<T: Display + ?Sized>(self, value: &T, output: &mut Output) {
            display(value).append_html_to(output);
        }
    }
}

/// Inline script tag
///
/// # Usage
/// ```
/// let page = maud::html! {
///    (maud::script!{
///        console.log("Hello,");
///        console.log("world!");
///    })
/// };
/// assert_eq!(
///     page.into_string(),
///     r#"<script>console.log("Hello,"); console.log("world!");</script>"#
/// );
/// ```
#[macro_export]
macro_rules! script {
    ($($t:tt)*) => {
        $crate::PreEscaped(concat!("<script>", stringify!($($t)*), "</script>"))
    };
}

/// Inline style tag
///
/// # Usage
///
/// ```
/// let page = maud::html! {
///    (maud::style!{
///        .red { color: red }
///        .green { color: green }
///    })
/// };
/// assert_eq!(
///     page.into_string(),
///     "<style>.red { color: red }.green { color: green }</style>"
/// );
/// ```
#[macro_export]
macro_rules! style {
    ($($t:tt)*) => {
        $crate::PreEscaped(concat!("<style>", stringify!($($t)*), "</style>"))
    };
}
