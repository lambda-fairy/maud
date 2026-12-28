use std::sync::{Arc, Mutex};

use axum::{
    Router,
    extract::{Form, State},
};
use axum_extra::routing::{RouterExt, TypedPath};
use maud::{DOCTYPE, Html, html};
use serde::Deserialize;

type AppState = Arc<Mutex<TodoState>>;

struct TodoState {
    next_id: u64,
    todos: Vec<Todo>,
}

struct Todo {
    id: u64,
    title: String,
    completed: bool,
}

#[derive(Deserialize)]
struct TodoInput {
    title: String,
}

#[derive(TypedPath)]
#[typed_path("/")]
struct IndexPath;

#[derive(TypedPath)]
#[typed_path("/todos")]
struct TodosPath;

#[derive(TypedPath, Deserialize)]
#[typed_path("/todos/{id}/toggle")]
struct ToggleTodoPath {
    id: u64,
}

#[derive(TypedPath, Deserialize)]
#[typed_path("/todos/{id}")]
struct DeleteTodoPath {
    id: u64,
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(TodoState {
        next_id: 1,
        todos: Vec::new(),
    }));

    let app = Router::new()
        .typed_get(index)
        .typed_post(create_todo)
        .typed_post(toggle_todo)
        .typed_delete(delete_todo)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("[::1]:3000")
        .await
        .expect("failed to bind to port 3000");

    axum::serve(listener, app).await.expect("server failed");
}

async fn index(_: IndexPath, State(state): State<AppState>) -> Html {
    let state = state.lock().expect("todo state lock poisoned");
    page(&state.todos)
}

async fn create_todo(
    _: TodosPath,
    State(state): State<AppState>,
    Form(input): Form<TodoInput>,
) -> Html {
    let title = input.title.trim();
    let mut state = state.lock().expect("todo state lock poisoned");

    if !title.is_empty() {
        let id = state.next_id;
        state.next_id = state.next_id.strict_add(1);
        state.todos.push(Todo {
            id,
            title: title.to_owned(),
            completed: false,
        });
    }

    todo_list(&state.todos)
}

async fn toggle_todo(ToggleTodoPath { id }: ToggleTodoPath, State(state): State<AppState>) -> Html {
    let mut state = state.lock().expect("todo state lock poisoned");

    if let Some(todo) = state.todos.iter_mut().find(|todo| todo.id == id) {
        todo.completed = !todo.completed;
    }

    todo_list(&state.todos)
}

async fn delete_todo(DeleteTodoPath { id }: DeleteTodoPath, State(state): State<AppState>) -> Html {
    let mut state = state.lock().expect("todo state lock poisoned");
    state.todos.retain(|todo| todo.id != id);
    todo_list(&state.todos)
}

const STYLE: Html = html! {
    style {
        r#"
        :root {
            font: 20px/1.2 Futura, sans-serif;
            background: linear-gradient(
                to top right,
                rebeccapurple,
                rgb(from rebeccapurple calc(r + 50) calc(g + 30) calc(b + 30))
            );
            min-height: 100%;
        }
        input, button {
            font: inherit;
        }
        body {
            max-width: 36rem;
            margin: 3rem auto;
            padding: 1rem 2rem;
            background: cornsilk;
            box-shadow: 0 0 .5rem cornsilk;
            contain: content;
            border-radius: 1rem;
        }
        form {
            display: flex;
            gap: .5rem;
        }
        input[type='text'] {
            flex: 1;
        }
        input[type='text'], button {
            padding: .25rem .5rem;
        }
        #todo-list {
            margin-top: 2rem;
        }
        .todo {
            display: flex;
            align-items: center;
            gap: .75rem;
            padding: .75rem;
        }
        .todo:not(:first-child) {
            border-top: .25rem solid rgb(from rebeccapurple r g b / .2);
        }
        .todo-title {
            flex: 1;
        }
        .completed {
            text-decoration: line-through;
            color: #777;
        }
        "#
    }
};

fn page(todos: &[Todo]) -> Html {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Todo MVC" }
                script src="https://unpkg.com/htmx.org@2.0.4" defer {}
                (STYLE)
            }
            body {
                h1 { "Todos" }
                form
                    hx-post=(TodosPath)
                    hx-target="#todo-list"
                    hx-swap="outerHTML"
                    hx-on::after-request="this.reset()"
                {
                    input
                        #title
                        name="title"
                        type="text"
                        aria-label="New todo"
                        required
                        autocomplete="off";
                    button type="submit" { "Add" }
                }
                (todo_list(todos))
            }
        }
    }
}

fn todo_list(todos: &[Todo]) -> Html {
    html! {
        section #todo-list aria-live="polite" {
            @if todos.is_empty() {
                p { "No todos yet" }
            } @else {
                @for todo in todos {
                    div .todo {
                        input
                            type="checkbox"
                            checked[todo.completed]
                            hx-post=(ToggleTodoPath { id: todo.id })
                            hx-trigger="change"
                            hx-target="#todo-list"
                            hx-swap="outerHTML"
                            aria-label={ "Toggle " (todo.title) };
                        span .todo-title.completed[todo.completed] {
                            (todo.title)
                        }
                        button
                            type="button"
                            hx-delete=(DeleteTodoPath { id: todo.id })
                            hx-target="#todo-list"
                            hx-swap="outerHTML"
                            aria-label={ "Delete " (todo.title) }
                        {
                            "Delete"
                        }
                    }
                }
            }
        }
    }
}
