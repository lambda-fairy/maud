# Web framework integration

Maud includes support for these web frameworks: [Actix], [Rocket], [Axum], [Poem], and [Salvo].

[Actix]: https://actix.rs/
[Rocket]: https://rocket.rs/
[Axum]: https://docs.rs/axum/
[Warp]: https://seanmonstar.com/blog/warp/
[Submillisecond]: https://github.com/lunatic-solutions/submillisecond
[Poem]: https://github.com/poem-web/poem
[Salvo]: https://salvo.rs

# Actix

Actix support is available with the "actix-web" feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["actix-web"] }
# ...
```

Actix request handlers can return `Html`, which implements the `actix_web::Responder` trait.

```rust,no_run
use actix_web::{App, HttpServer, get};
use maud::{Html, html};
use std::io;

#[get("/")]
async fn index() -> Html {
    html! {
        html {
            body {
                h1 { "Hello World!" }
            }
        }
    }
}

#[actix_web::main]
async fn main() -> io::Result<()> {
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
```

# Rocket

Rocket works in a similar way, except using the `rocket` feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["rocket"] }
# ...
```

For Rocket 0.3.x and 0.4.x, pin the maud dependency to 0.25.0 in `Cargo.toml`
```toml
# ...
[dependencies]
maud = { version = "0.25.0", features = ["rocket"] }
# ...
```

For Rocket 0.4.11, also configure a `rust-toolchain.toml`:
```toml
# https://github.com/rwf2/Rocket/issues/2965
# Upgrading beyond nightly-2024-12-15 (channel = "1.85.0") will result in the
# following error when compiling Rocket 0.4.11:
# error[E0520]: `to_string` specializes an item from a parent `impl`, but that
# item is not marked `default`
channel = "nightly-2024-12-15"
```

Maud adds a `Responder` implementation for `Html`, so you can return the rendered result directly:

```rust,no_run
use maud::{Html, html};
use rocket::{get, routes};

#[get("/<name>")]
fn hello(name: &str) -> Html {
    html! {
        h1 { "Hello, " (name) "!" }
        p { "Nice to meet you!" }
    }
}

#[rocket::launch]
fn launch() -> _ {
    rocket::build().mount("/", routes![hello])
}
```

# Axum

Axum support is available with the "axum" feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["axum"] }
# ...
```

This adds an implementation of `IntoResponse` for `Html`.
Render the template to `Html` before returning it as a response.

```rust,no_run
use maud::{Html, html};
use axum::{Router, routing::get};

async fn hello_world() -> Html {
    html! {
        h1 { "Hello, World!" }
    }
}

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new().route("/", get(hello_world));

    // run it with hyper on localhost:3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app.into_make_service()).await.unwrap();
}
```

# Warp

Warp support is available with the "warp" feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["warp"] }
# ...
```

This enables `Html` to be used as a `warp::Reply`.

```rust,no_run
use maud::html;
use warp::Filter;

#[tokio::main]
async fn main() {
    let hello = warp::any().map(|| html! { h1 { "Hello, world!" } });
    warp::serve(hello).run(([127, 0, 0, 1], 8000)).await;
}
```

# Submillisecond

Submillisecond support is available with the "submillisecond" feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["submillisecond"] }
# ...
```

This adds an implementation of `IntoResponse` for `Html`.

```rust,no_run
use maud::{html, Html};
use std::io::Result;
use submillisecond::{router, Application};

fn main() -> Result<()> {
    Application::new(router! {

        GET "/hello" => helloworld
    })
    .serve("0.0.0.0:3000")
}

fn helloworld() -> Html {
    html! {
        h1 { "Hello, World!" }
    }
}
```

# Poem

Poem support is available with the "poem" feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["poem"] }
# ...
```

This adds an implementation of `poem::IntoResponse` for `Html`.

```rust,no_run
use maud::{html, Html};
use poem::{get, handler, listener::TcpListener, Route, Server};

#[handler]
fn hello_world() -> Html {
    html! {
        h1 { "Hello, World!" }
    }
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new().at("/hello", get(hello_world));
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .name("hello-world")
        .run(app)
        .await
}
```

# Salvo

Salvo support is available with the "salvo" feature:

```toml
# ...
[dependencies]
maud = { version = "*", features = ["salvo"] }
# ...
```

This adds an implementation of `Scribe` for `Html`.

```rust,no_run
use maud::html;
use salvo::prelude::*;

#[handler]
async fn hello_world(res: &mut Response) {
    res.render(html! {
        h1 { "Hello, World!" }
    });
}

#[tokio::main]
async fn main() {
    let app = Router::with_path("/").get(hello_world);

    let listener = TcpListener::new("0.0.0.0:3000").bind().await;

    Server::new(listener).serve(app).await;
}
```
