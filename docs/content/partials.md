# Partials

Maud does not have a built-in concept of partials or sub-templates.
Instead, compose templates with functions that return `Html`.

The following example defines a `header` and `footer` function.
These functions are combined to form the final `page`.

```rust
use maud::{DOCTYPE, Html, html};

/// A basic header with a dynamic `page_title`.
fn header(page_title: &str) -> Html {
    html! {
        (DOCTYPE)
        meta charset="utf-8";
        title { (page_title) }
    }
}

/// A static footer.
fn footer() -> Html {
    html! {
        footer {
            a href="rss.atom" { "RSS Feed" }
        }
    }
}

/// The final page template, including `header` and `footer`.
///
/// Additionally takes a `greeting_box` that is of type `Html`, not `&str`.
pub fn page(title: &str, greeting_box: Html) -> Html {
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
# use maud::{Html, html};
# fn page(title: &str, greeting_box: Html) -> Html {
#     html! { (title) (greeting_box) }
# }
let page = page("Hello!", html! {
    div { "Greetings, Maud." }
});
println!("{}", page.into_string());
```
