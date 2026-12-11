# Splices and toggles

## Splices: `(foo)`

Use `(foo)` syntax to insert the value of `foo` at runtime.
Any HTML special characters are escaped by default.

```rust
let best_pony = "Pinkie Pie";
let numbers = [1, 2, 3, 4];
# let _ = maud::
html! {
    p { "Hi, " (best_pony) "!" }
    p {
        "I have " (numbers.len()) " numbers, "
        "and the first one is " (numbers[0])
    }
}
# ;
```

Arbitrary Rust code can be included in a splice by using a [block].
This can be helpful for complex expressions that would be difficult to read otherwise.

```rust
# struct Foo;
# impl Foo { fn time(self) -> Bar { Bar } }
# struct Bar;
# impl Bar { fn format(self, _: &str) -> &str { "" } }
# fn something_convertible_to_foo() -> Option<Foo> { Some(Foo) }
# fn test() -> Option<()> {
use maud::{ToHtml, html};
let f: Foo = something_convertible_to_foo()?;
let _ = html! {
    p {
        (f.time().format("%H%Mh"))
    }
};
# Some(())
# }
```

[block]: https://doc.rust-lang.org/reference.html#block-expressions

### Splices in attributes

Splices work in attributes as well.

```rust
let secret_message = "Surprise!";
# let _ = maud::
html! {
    p title=(secret_message) {
        "Nothing to see here, move along."
    }
}
# ;
```

To concatenate multiple values within an attribute, wrap the whole thing in braces.
This syntax is useful for building URLs.

```rust
const GITHUB: &'static str = "https://github.com";
# let _ = maud::
html! {
    a href={ (GITHUB) "/lambda-fairy/maud" } {
        "Fork me on GitHub"
    }
}
# ;
```

### Splices in classes and IDs

Splices can also be used in classes and IDs.

```rust
let name = "rarity";
let severity = "critical";
# let _ = maud::
html! {
    aside #(name) {
        p.{ "color-" (severity) } { "This is the worst! Possible! Thing!" }
    }
}
# ;
```

### What can be spliced?

You can splice any value that implements [`ToHtml`][ToHtml] or [`Display`][Display].
Most primitive types (such as `str` and `i32`) implement this trait, so they should work out of the box.

To customize rendering for a custom type, implement the [`ToHtml`][ToHtml] trait.
To insert already-safe HTML without escaping, use [`Html::from_already_escaped`][from-already-escaped].
See the [traits](render-trait.md) section for details.

```rust
use maud::{Html, html};
let post = "<p>Pre-escaped</p>";
let _ = html! {
    h1 { "My super duper blog post" }
    // XSS-SAFETY: This hardcoded HTML contains no user input.
    (Html::from_already_escaped_const(post))
};
```

[ToHtml]: https://docs.rs/maud/*/maud/trait.ToHtml.html
[Display]: https://doc.rust-lang.org/std/fmt/trait.Display.html
[from-already-escaped]: https://docs.rs/maud/*/maud/struct.Html.html#method.from_already_escaped

## Toggles: `[foo]`

Use `[foo]` syntax to show or hide classes and [boolean attributes](https://developer.mozilla.org/en-US/docs/Glossary/Boolean/HTML) on a HTML element based on a boolean expression `foo`.

Toggle boolean attributes:

```rust
let allow_editing = true;
# let _ = maud::
html! {
    p contenteditable[allow_editing] {
        "Edit me, I "
        em { "dare" }
        " you."
    }
}
# ;
```

And classes:

```rust
let cuteness = 95;
# let _ = maud::
html! {
    p.cute[cuteness > 50] { "Squee!" }
}
# ;
```

### Optional attributes with values: `title=[Some("value")]`

Add optional attributes to an element using `attr=[value]` syntax, with *square* brackets.
These are only rendered if the value is `Some<T>`, and entirely omitted if the value is `None`.

```rust
# let _ = maud::
html! {
    p title=[Some("Good password")] { "Correct horse" }

    @let value = Some(42);
    input value=[value];

    @let title: Option<&str> = None;
    p title=[title] { "Battery staple" }
}
# ;
```
