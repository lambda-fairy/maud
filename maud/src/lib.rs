#![no_std]

//! A macro for writing HTML templates.
//!
//! This documentation only describes the runtime API. For a general
//! guide, check out the [book] instead.
//!
//! [book]: https://maud.lambda.xyz/

#![doc(html_root_url = "https://docs.rs/maud/0.27.0")]

extern crate alloc;

use alloc::{borrow::Cow, boxed::Box, string::String};
use core::fmt::{self, Arguments, Display, Write};

/// Creates an HTML template using Maud syntax.
///
/// The resulting value implements [`Template`], which can be rendered to HTML
/// using [`Template::render`] or [`Template::render_to_string`].
///
/// See the [book] for a general guide on using this macro.
///
/// [book]: https://maud.lambda.xyz/
///
/// # Example
///
/// ```
/// use maud::html;
///
/// let name = "Lyra";
/// let template = html! {
///     p { "Hi, " (name) "!" }
/// };
/// assert_eq!(template.render_to_string(), "<p>Hi, Lyra!</p>");
/// ```
pub use maud_macros::html;

mod escape;

#[cfg(feature = "json")]
extern crate std;

#[cfg(feature = "json")]
pub mod json;

/// A template that can be rendered to HTML.
#[must_use = "`html!` does nothing until it is rendered"]
pub trait Template: ToHtml {
    /// Renders the template to HTML.
    fn render(&self) -> Html;

    /// Renders the template to an HTML string.
    fn render_to_string(&self) -> String {
        self.render().into_string()
    }

    /// Renders the template to HTML, reusing the storage from the given buffer.
    ///
    /// Any existing data in the buffer is discarded; only the capacity is
    /// preserved. This is useful for reusing a buffer across multiple
    /// renderings to reduce allocations.
    ///
    /// **This is a niche method.** If you don't need the flexibility, use
    /// [`Template::render`] instead.
    fn render_with_buffer(&self, mut buffer: String) -> Html {
        buffer.clear();
        let mut context = Context { buffer };
        self.append_html_to(&mut context);
        // XSS-SAFETY: `Context` ensures that all data written to it is escaped for HTML.
        Html::from_already_escaped(context.buffer)
    }
}

/// Represents the context for rendering an HTML template.
///
/// This wraps a `String` buffer and ensures that data written to it is HTML
/// escaped.
///
/// There's no public way to create a `Context` directly. Instead, use the
/// [`html!`] macro and call [`Template::render`] to render the result.
pub struct Context {
    buffer: String,
}

impl Context {
    /// Runs a closure with a new `Context`, using a new buffer with the given
    /// capacity.
    ///
    /// This is a private method that's used by [`Template::render`].
    fn render_with_capacity(capacity: usize, action: impl FnOnce(&mut Context)) -> Html {
        let mut context = Context {
            buffer: String::with_capacity(capacity),
        };
        action(&mut context);
        // XSS-SAFETY: `Context` ensures that all data written to it is escaped for HTML.
        Html::from_already_escaped(context.buffer)
    }

    /// Appends a value to the `Context`, escaping it for HTML.
    pub fn push(&mut self, value: impl ToHtml) {
        value.append_html_to(self);
    }

    /// Appends a string to the `Context`, escaping it for HTML.
    ///
    /// This is private as users can call [`Context::push`] instead.
    fn push_text(&mut self, s: &str) {
        escape::escape_to_string(s, &mut self.buffer);
    }

    /// Appends a string to the `Context` without escaping it.
    ///
    /// It's recommended to add an `// XSS-SAFETY:` comment that explains why
    /// the string is safe to insert without escaping.
    ///
    /// # Example
    ///
    /// ```
    /// use maud::Context;
    ///
    /// fn hello(context: &mut Context) {
    ///     // XSS-SAFETY: This string is hardcoded and does not contain any user input.
    ///     context.push_already_escaped("<p>Hello, Pinkie Pie.</p>");
    /// }
    /// ```
    pub fn push_already_escaped(&mut self, s: &str) {
        self.buffer.push_str(s);
    }
}

impl fmt::Write for Context {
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
/// use maud::{Context, ToHtml, html};
///
/// /// Provides a shorthand for linking to a CSS stylesheet.
/// pub struct Stylesheet(&'static str);
///
/// impl ToHtml for Stylesheet {
///     fn append_html_to(&self, context: &mut Context) {
///         context.push(html! {
///             link rel="stylesheet" type="text/css" href=(self.0);
///         });
///     }
/// }
/// ```
pub trait ToHtml {
    /// Appends an HTML representation of `self` to the given buffer.
    fn append_html_to(&self, context: &mut Context);
}

impl ToHtml for str {
    fn append_html_to(&self, context: &mut Context) {
        context.push_text(self);
    }
}

impl ToHtml for String {
    fn append_html_to(&self, context: &mut Context) {
        context.push_text(self);
    }
}

impl ToHtml for Cow<'_, str> {
    fn append_html_to(&self, context: &mut Context) {
        context.push_text(self);
    }
}

impl ToHtml for Arguments<'_> {
    fn append_html_to(&self, context: &mut Context) {
        let _ = context.write_fmt(*self);
    }
}

impl<T: ToHtml + ?Sized> ToHtml for &T {
    fn append_html_to(&self, context: &mut Context) {
        T::append_html_to(self, context);
    }
}

impl<T: ToHtml + ?Sized> ToHtml for &mut T {
    fn append_html_to(&self, context: &mut Context) {
        T::append_html_to(self, context);
    }
}

impl<T: ToHtml + ?Sized> ToHtml for Box<T> {
    fn append_html_to(&self, context: &mut Context) {
        T::append_html_to(self, context);
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<T: ToHtml + ?Sized> ToHtml for alloc::sync::Arc<T> {
    fn append_html_to(&self, context: &mut Context) {
        T::append_html_to(self, context);
    }
}

macro_rules! impl_to_html_with_display {
    ($($ty:ty)*) => {
        $(
            impl ToHtml for $ty {
                fn append_html_to(&self, context: &mut Context) {
                    format_args!("{self}").append_html_to(context);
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
                fn append_html_to(&self, context: &mut Context) {
                    // XSS-SAFETY: `itoa` is guaranteed to produce ASCII digits
                    // and hyphens which do not need escaping.
                    context.push_already_escaped(itoa::Buffer::new().format(*self));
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
/// assert_eq!(html.render_to_string(), "My IP address is: 127.0.0.1");
/// ```
pub fn display(value: impl Display) -> impl ToHtml {
    struct DisplayWrapper<T>(T);

    impl<T: Display> ToHtml for DisplayWrapper<T> {
        fn append_html_to(&self, context: &mut Context) {
            format_args!("{0}", self.0).append_html_to(context);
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
    fn append_html_to(&self, context: &mut Context) {
        // XSS-SAFETY: `Html` already contains valid HTML.
        context.push_already_escaped(self.inner.as_ref());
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
    use core::{
        pin::Pin,
        task::{Context, Poll},
    };

    use crate::Html;
    use actix_web_dep::{
        HttpRequest, HttpResponse, Responder,
        body::{BodySize, MessageBody},
        http::header,
        web::Bytes,
    };
    use alloc::string::String;

    impl MessageBody for Html {
        type Error = <String as MessageBody>::Error;

        fn size(&self) -> BodySize {
            self.inner.size()
        }

        fn poll_next(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Option<Result<Bytes, Self::Error>>> {
            Pin::new(&mut self.get_mut().inner).poll_next(cx)
        }
    }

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
    use crate::{Context, Html, Template, ToHtml, display};
    use alloc::string::String;
    use core::fmt::Display;

    pub struct TemplateFn<F> {
        pub size_hint: usize,
        pub closure: F,
    }

    impl<F: Fn(&mut Context)> ToHtml for TemplateFn<F> {
        fn append_html_to(&self, context: &mut Context) {
            (self.closure)(context);
        }
    }

    impl<F: Fn(&mut Context)> Template for TemplateFn<F> {
        fn render(&self) -> Html {
            Context::render_with_capacity(self.size_hint, |context| (self.closure)(context))
        }
    }

    impl<F: Fn(&mut Context)> TemplateFn<F> {
        pub fn new(size_hint: usize, closure: F) -> TemplateFn<F> {
            Self { size_hint, closure }
        }

        // Re-declare as inherent methods so they can be called without
        // importing `Template`
        pub fn render(&self) -> Html {
            <Self as Template>::render(self)
        }
        pub fn render_to_string(&self) -> String {
            <Self as Template>::render_to_string(self)
        }
        pub fn render_with_buffer(&self, buffer: String) -> Html {
            <Self as Template>::render_with_buffer(self, buffer)
        }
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
        pub fn render_to<T: ToHtml + ?Sized>(self, value: &T, context: &mut Context) {
            value.append_html_to(context);
        }
    }

    impl ViaDisplayTag {
        pub fn render_to<T: Display + ?Sized>(self, value: &T, context: &mut Context) {
            display(value).append_html_to(context);
        }
    }
}
