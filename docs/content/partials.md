# Partials

Maud does not have a built-in concept of partials or sub-templates.
Instead, compose templates with functions that return `impl ToHtml`.
Use `html_lazy!` instead of `html!` to avoid intermediate allocations.

To build a complete HTML document,
put `(DOCTYPE)` before the `html` element.
Here, `page` combines a shared `head` and `footer` with a greeting supplied by the caller.

```rust
use maud::{DOCTYPE, ToHtml, html_lazy};

fn head(page_title: &str) -> impl ToHtml {
    html_lazy! {
        head {
            meta charset="utf-8";
            title { (page_title) }
        }
    }
}

fn footer() -> impl ToHtml {
    html_lazy! {
        footer {
            a href="rss.atom" { "RSS Feed" }
        }
    }
}

pub fn page(title: &str, greeting_box: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        (DOCTYPE)
        html lang="en" {
            (head(title))
            body {
                h1 { (title) }
                (greeting_box)
                (footer())
            }
        }
    }
}

let page = page("Hello!", html_lazy! {
    div { "Greetings, Maud." }
}).to_html().into_string();
println!("{page}");
# assert_eq!(page, concat!(
#     "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Hello!</title></head>",
#     "<body><h1>Hello!</h1><div>Greetings, Maud.</div>",
#     "<footer><a href=\"rss.atom\">RSS Feed</a></footer></body></html>",
# ));
```

Call `.to_html()` to render the page as an `Html` value
and `.into_string()` to get the HTML source.
