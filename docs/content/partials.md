# Partials

Maud does not have a built-in concept of partials or sub-templates.
Instead, compose templates with functions that return `impl Template`.
This keeps each partial lazy and avoids allocating an intermediate `Html`.

The following example defines a `header` and `footer` function.
These functions are combined to form the final `page`.

```rust
use maud::{DOCTYPE, Template, html};

/// A basic header with a dynamic `page_title`.
fn header(page_title: &str) -> impl Template {
    html! {
        (DOCTYPE)
        meta charset="utf-8";
        title { (page_title) }
    }
}

/// A static footer.
fn footer() -> impl Template {
    html! {
        footer {
            a href="rss.atom" { "RSS Feed" }
        }
    }
}

/// The final page template, including `header` and `footer`.
///
/// Additionally takes a `greeting_box` that implements `Template`, not `&str`.
pub fn page(title: &str, greeting_box: impl Template) -> impl Template {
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
# use maud::{Template, html};
# fn page(title: &str, greeting_box: impl Template) -> impl Template {
#     html! { (title) (greeting_box) }
# }
let page = page("Hello!", html! {
    div { "Greetings, Maud." }
});
println!("{}", page.render().into_string());
```
