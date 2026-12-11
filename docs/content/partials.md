# Partials

Maud does not have a built-in concept of partials or sub-templates.
Instead, compose templates with functions that return `impl ToHtml`.
This keeps each partial lazy and avoids allocating an intermediate `Html`.

The following example defines a `header` and `footer` function.
These functions are combined to form the final `page`.

```rust
use maud::{DOCTYPE, ToHtml, html};

/// A basic header with a dynamic `page_title`.
fn header(page_title: &str) -> impl ToHtml {
    html! {
        (DOCTYPE)
        meta charset="utf-8";
        title { (page_title) }
    }
}

/// A static footer.
fn footer() -> impl ToHtml {
    html! {
        footer {
            a href="rss.atom" { "RSS Feed" }
        }
    }
}

/// The final page template, including `header` and `footer`.
///
/// Additionally takes a `greeting_box` that implements `ToHtml`, not `&str`.
pub fn page(title: &str, greeting_box: impl ToHtml) -> impl ToHtml {
    html! {
        // Add the header markup to the page
        (header(title))
        h1 { (title) }
        (greeting_box)
        (footer())
    }
}
```

Using the `page` function will return the markup for the whole page.
Here's an example:

```rust
# use maud::{html, ToHtml};
# fn page(title: &str, greeting_box: impl ToHtml) -> impl ToHtml {
#     html! { (title) (greeting_box) }
# }
let page = page("Hello!", html! {
    div { "Greetings, Maud." }
});
println!("{}", page.to_html().into_string());
```
