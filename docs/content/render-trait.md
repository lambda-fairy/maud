# The `ToHtml` trait

For most types, Maud uses [`std::fmt::Display`][Display] to convert [`(spliced)`](splices-toggles.md) values to HTML, escaping the result automatically.
To customize how a type is rendered, implement [`ToHtml`][ToHtml].

Below are some examples of implementing `ToHtml`.
Feel free to use these snippets in your own project!

## Example: a shorthand for including CSS stylesheets

When writing a web page, it can be annoying to write `link rel="stylesheet"` over and over again.
This example provides a shorthand for linking to CSS stylesheets.

Note the use of [`html_lazy!`][html_lazy].
This avoids an intermediate allocation and writes to the `Output` directly.

```rust
use maud::{Output, ToHtml, html_lazy};

/// Links to a CSS stylesheet at the given path.
struct Css(&'static str);

impl ToHtml for Css {
    fn append_html_to(&self, output: &mut Output) {
        output.push(html_lazy! {
            link rel="stylesheet" type="text/css" href=(self.0);
        });
    }
}
```

In this case, since the result of `html_lazy!` already implements `ToHtml`, you can return that instead.

```rust
use maud::{ToHtml, html_lazy};

/// Links to a CSS stylesheet at the given path.
fn css(url: &'static str) -> impl ToHtml {
    html_lazy! {
        link rel="stylesheet" type="text/css" href=(url);
    }
}
```

## Example: a wrapper that calls `std::fmt::Debug`

When debugging an application, it can be useful to see its internal state.
But these internal data types often don't implement `Display`.
This wrapper lets us use the [`Debug`][Debug] trait instead.

`Output` escapes text written to it, so formatting directly into it is safe.

```rust
use maud::{Output, ToHtml};
use std::fmt;
use std::fmt::Write as _;

/// Renders the given value using its `Debug` implementation.
struct Debug<T: fmt::Debug>(T);

impl<T: fmt::Debug> ToHtml for Debug<T> {
    fn append_html_to(&self, output: &mut Output) {
        write!(output, "{:?}", self.0).unwrap();
    }
}
```

## Example: rendering Markdown using `pulldown-cmark` and `ammonia`

[`pulldown-cmark`][pulldown-cmark] is a popular library for converting Markdown to HTML.

We also use the [`ammonia`][ammonia] library, which sanitizes the resulting markup.

```rust
use ammonia;
use maud::{Html, Output, ToHtml};
use pulldown_cmark::{Parser, html};

/// Renders a block of Markdown using `pulldown-cmark`.
struct Markdown<T>(T);

impl<T: AsRef<str>> ToHtml for Markdown<T> {
    fn append_html_to(&self, output: &mut Output) {
        // Generate raw HTML
        let mut unsafe_html = String::new();
        let parser = Parser::new(self.0.as_ref());
        html::push_html(&mut unsafe_html, parser);
        // Sanitize it with ammonia
        let safe_html = ammonia::clean(&unsafe_html);
        // XSS-SAFETY: ammonia sanitizes the generated HTML.
        output.push_already_escaped(&safe_html);
    }
}
```

[Debug]: https://doc.rust-lang.org/std/fmt/trait.Debug.html
[Display]: https://doc.rust-lang.org/std/fmt/trait.Display.html
[ToHtml]: https://docs.rs/maud/*/maud/trait.ToHtml.html
[html_lazy]: https://docs.rs/maud/*/maud/macro.html_lazy.html
[pulldown-cmark]: https://docs.rs/pulldown-cmark/0.0.8/pulldown_cmark/index.html
[ammonia]: https://github.com/notriddle/ammonia
