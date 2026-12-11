use maud::{Context, Html, ToHtml, html};

#[test]
fn issue_21() {
    macro_rules! greet {
        () => {{
            let name = "Pinkie Pie";
            html! {
                p { "Hello, " (name) "!" }
            }
        }};
    }

    assert_eq!(
        greet!().to_html().into_string(),
        "<p>Hello, Pinkie Pie!</p>"
    );
}

#[test]
fn issue_21_2() {
    macro_rules! greet {
        ($name:expr) => {{
            html! {
                p { "Hello, " ($name) "!" }
            }
        }};
    }

    assert_eq!(
        greet!("Pinkie Pie").to_html().into_string(),
        "<p>Hello, Pinkie Pie!</p>"
    );
}

#[test]
fn issue_23() {
    macro_rules! wrapper {
        ($($x:tt)*) => {{
            html! { $($x)* }
        }}
    }

    let name = "Lyra";
    let result = wrapper!(p { "Hi, " (name) "!" });
    assert_eq!(result.to_html().into_string(), "<p>Hi, Lyra!</p>");
}

#[test]
fn issue_97() {
    struct Pinkie;
    impl ToHtml for Pinkie {
        fn append_html_to(&self, context: &mut Context) {
            let x = 42;
            html! { (x) }.append_html_to(context);
        }
    }

    assert_eq!(html! { (Pinkie) }.to_html().into_string(), "42");
}

#[test]
fn only_display() {
    use core::fmt::Display;

    struct OnlyDisplay;
    impl Display for OnlyDisplay {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "<hello>")
        }
    }

    assert_eq!(
        html! { (OnlyDisplay) }.to_html().into_string(),
        "&lt;hello&gt;"
    );
    assert_eq!(
        html! { (&OnlyDisplay) }.to_html().into_string(),
        "&lt;hello&gt;"
    );
    assert_eq!(
        html! { (&&OnlyDisplay) }.to_html().into_string(),
        "&lt;hello&gt;"
    );
    assert_eq!(
        html! { (&&&OnlyDisplay) }.to_html().into_string(),
        "&lt;hello&gt;"
    );
    assert_eq!(
        html! { (&&&&OnlyDisplay) }.to_html().into_string(),
        "&lt;hello&gt;"
    );
}

#[test]
fn prefer_render_over_display() {
    use core::fmt::Display;

    struct RenderAndDisplay;
    impl Display for RenderAndDisplay {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "<display>")
        }
    }
    impl ToHtml for RenderAndDisplay {
        fn append_html_to(&self, context: &mut Context) {
            // XSS-SAFETY: Bypassing escaping for testing purposes.
            context.push_already_escaped("<render>");
        }
    }

    assert_eq!(
        html! { (RenderAndDisplay) }.to_html().into_string(),
        "<render>"
    );
    assert_eq!(
        html! { (&RenderAndDisplay) }.to_html().into_string(),
        "<render>"
    );
    assert_eq!(
        html! { (&&RenderAndDisplay) }.to_html().into_string(),
        "<render>"
    );
    assert_eq!(
        html! { (&&&RenderAndDisplay) }.to_html().into_string(),
        "<render>"
    );
    assert_eq!(
        html! { (&&&&RenderAndDisplay) }.to_html().into_string(),
        "<render>"
    );

    assert_eq!(
        html! { (maud::display(RenderAndDisplay)) }
            .to_html()
            .into_string(),
        "&lt;display&gt;"
    );
}

#[test]
fn default() {
    assert_eq!(Html::default().into_string(), "");
}

#[test]
fn render_arc() {
    let arc = std::sync::Arc::new("foo");
    assert_eq!(html! { (arc) }.to_html().into_string(), "foo");
}
