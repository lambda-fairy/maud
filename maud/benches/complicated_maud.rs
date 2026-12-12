#![feature(test)]

extern crate test;

use std::fmt::Display;

use maud::{ToHtml, html_lazy};

#[derive(Debug)]
struct Entry {
    name: &'static str,
    score: u32,
}

mod btn {
    use maud::{Context, ToHtml, html_lazy};

    #[derive(Copy, Clone)]
    pub enum RequestMethod {
        Get,
        Post,
    }

    #[derive(Copy, Clone)]
    pub struct Button<'a> {
        label: &'a str,
        path: &'a str,
        req_meth: RequestMethod,
    }

    impl<'a> Button<'a> {
        pub fn new(label: &'a str, path: &'a str) -> Button<'a> {
            Button {
                label,
                path,
                req_meth: RequestMethod::Get,
            }
        }

        pub fn with_method(mut self, meth: RequestMethod) -> Button<'a> {
            self.req_meth = meth;
            self
        }
    }

    impl ToHtml for Button<'_> {
        fn append_html_to(&self, context: &mut Context) {
            match self.req_meth {
                RequestMethod::Get => {
                    context.push(html_lazy! { a.btn href=(self.path) { (self.label) } });
                }
                RequestMethod::Post => {
                    context.push(html_lazy! {
                        form method="POST" action=(self.path) {
                            input.btn type="submit" value=(self.label);
                        }
                    });
                }
            }
        }
    }
}

fn layout(title: impl Display, inner: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        html {
            head {
                title { (title) }
            }
            body {
                (inner)
            }
        }
    }
}

#[bench]
fn render_complicated_template(b: &mut test::Bencher) {
    let year = test::black_box("2015");
    let teams = test::black_box(vec![
        Entry {
            name: "Jiangsu",
            score: 43,
        },
        Entry {
            name: "Beijing",
            score: 27,
        },
        Entry {
            name: "Guangzhou",
            score: 22,
        },
        Entry {
            name: "Shandong",
            score: 12,
        },
    ]);
    let teams = &teams;
    b.iter(|| {
        use crate::btn::{Button, RequestMethod};
        layout(
            format_args!("Homepage of {year}"),
            html_lazy! {
                h1 { "Hello there!" }

                @for entry in teams {
                    div {
                        strong { (entry.name) ": " (entry.score) }
                        (Button::new("Edit", "edit"))
                        (Button::new("Delete", "edit")
                                    .with_method(RequestMethod::Post))
                    }
                }
            },
        )
        .to_html()
    });
}
