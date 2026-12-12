# Partials

Maud does not have a built-in concept of partials or sub-templates.
Instead, compose templates with functions that return `impl ToHtml`.
Use `html_lazy!` instead of `html!` to avoid intermediate allocations.

The following example defines a `header` and `footer` function.
These functions are combined to form the final `page`.

```rust
use maud::{DOCTYPE, ToHtml, html_lazy};

/// A basic header with a dynamic `page_title`.
fn header(page_title: &str) -> impl ToHtml {
    html_lazy! {
        (DOCTYPE)
        meta charset="utf-8";
        title { (page_title) }
    }
}

/// A static footer.
fn footer() -> impl ToHtml {
    html_lazy! {
        footer {
            a href="rss.atom" { "RSS Feed" }
        }
    }
}

/// The final page template, including `header` and `footer`.
///
/// Additionally takes a `greeting_box` that implements `ToHtml`.
pub fn page(title: &str, greeting_box: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        // Add the header markup to the page
        (header(title))
        h1 { (title) }
        (greeting_box)
        (footer())
    }
}
```

Using the `page` function will return the markup for the whole page.
Call `.to_html()` to render it when a concrete `Html` value is needed:

```rust
# use maud::html_lazy;
# fn page(title: &str, greeting_box: impl ToHtml) -> impl ToHtml {
#     html_lazy! { (title) (greeting_box) }
# }
use maud::ToHtml;

let page = page("Hello!", html_lazy! {
    div { "Greetings, Maud." }
}).to_html();
println!("{}", page.into_string());
```
