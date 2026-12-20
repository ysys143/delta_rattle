//! A notepad on keratine: a JSON API under /api/notes and one page that uses it.
//!
//! Notes live in memory, so they are gone when the program stops.
//! `notepad` serves on port 8080; `notepad 9090` serves on port 9090.

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use kera_json::{FromJson, Json, JsonError, ToJson};
use keratine::{App, HttpError, Listen, Request, Response, ServerConfig, Shutdown, Status};

const MAX_TITLE: usize = 120;
const MAX_BODY: usize = 20_000;
const MAX_NOTES: usize = 500;

const PAGE: &str = r#"<!doctype html>
<html lang="ko">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>메모장</title>
<style>
  body { font-family: system-ui, sans-serif; max-width: 42rem; margin: 2rem auto; padding: 0 1rem; }
  form { display: grid; gap: .5rem; margin-bottom: 1.5rem; }
  input, textarea { font: inherit; padding: .5rem; }
  article { border: 1px solid #ccc; border-radius: .5rem; padding: .75rem 1rem; margin-bottom: .75rem; }
  article h2 { margin: 0 0 .25rem; font-size: 1.1rem; }
  article p { margin: .25rem 0 .5rem; white-space: pre-wrap; }
  small { color: #666; }
  #error { color: #b00020; min-height: 1.2rem; }
</style>
</head>
<body>
<h1>메모장</h1>
<form id="form">
  <input id="title" placeholder="제목" maxlength="120" required>
  <textarea id="body" rows="4" placeholder="내용"></textarea>
  <button type="submit">추가</button>
</form>
<div id="error"></div>
<section id="notes"></section>
<script>
const notes = document.getElementById('notes');
const errorBox = document.getElementById('error');
async function call(method, url, data) {
  const res = await fetch(url, {
    method,
    headers: data ? { 'Content-Type': 'application/json' } : {},
    body: data ? JSON.stringify(data) : undefined,
  });
  if (!res.ok) { throw new Error((await res.text()) || res.status); }
  return res.status === 204 ? null : res.json();
}
function render(list) {
  notes.replaceChildren(...list.map(n => {
    const el = document.createElement('article');
    const h = document.createElement('h2'); h.textContent = n.title;
    const p = document.createElement('p'); p.textContent = n.body;
    const s = document.createElement('small'); s.textContent = new Date(n.updatedAt).toLocaleString();
    const del = document.createElement('button'); del.textContent = '삭제';
    del.onclick = () => act(() => call('DELETE', '/api/notes/' + n.id));
    el.append(h, p, s, ' ', del);
    return el;
  }));
}
async function refresh() { render(await call('GET', '/api/notes')); }
async function act(f) {
  errorBox.textContent = '';
  try { await f(); await refresh(); } catch (e) { errorBox.textContent = e.message; }
}
document.getElementById('form').onsubmit = ev => {
  ev.preventDefault();
  const title = document.getElementById('title');
  const body = document.getElementById('body');
  act(async () => {
    await call('POST', '/api/notes', { title: title.value, body: body.value });
    title.value = ''; body.value = '';
  });
};
act(async () => {});
</script>
</body>
</html>
"#;

fn now_millis() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs() as i64 * 1000 + elapsed.subsec_millis() as i64,
        Err(_) => 0,
    }
}

#[derive(Clone, Debug)]
struct Note {
    id: i64,
    title: String,
    body: String,
    updated_at: i64,
}

impl ToJson for Note {
    fn to_json(&self) -> Json {
        Json::object()
            .with("id", self.id)
            .with("title", &self.title)
            .with("body", &self.body)
            .with("updatedAt", self.updated_at)
    }
}

/// What a client sends to create or change a note; both fields are optional, and a create needs a title.
#[derive(Debug, Default)]
struct NoteInput {
    title: Option<String>,
    body: Option<String>,
}

impl FromJson for NoteInput {
    fn from_json(json: &Json) -> Result<NoteInput, JsonError> {
        if json.as_object().is_none() {
            return Err(JsonError::new("expected an object"));
        }
        Ok(NoteInput { title: json.opt_str_field("title")?, body: json.opt_str_field("body")? })
    }
}

struct Store {
    next_id: i64,
    notes: Vec<Note>,
}

#[derive(Clone)]
struct Notes {
    store: Arc<Mutex<Store>>,
}

fn busy() -> HttpError {
    HttpError::new(Status::INTERNAL_SERVER_ERROR, "the note store is unavailable")
}

impl Notes {
    fn new() -> Notes {
        Notes { store: Arc::new(Mutex::new(Store { next_id: 1, notes: Vec::new() })) }
    }

    fn list(&self) -> Result<Vec<Note>, HttpError> {
        let store = self.store.lock().map_err(|_| busy())?;
        let mut notes = store.notes.clone();
        notes.reverse();
        Ok(notes)
    }

    fn add(&self, title: String, body: String) -> Result<Note, HttpError> {
        let mut store = self.store.lock().map_err(|_| busy())?;
        if store.notes.len() >= MAX_NOTES {
            return Err(HttpError::new(Status::UNPROCESSABLE_ENTITY, "too many notes"));
        }
        let note = Note { id: store.next_id, title, body, updated_at: now_millis() };
        store.next_id += 1;
        store.notes.push(note.clone());
        Ok(note)
    }

    fn find(&self, id: i64) -> Result<Option<Note>, HttpError> {
        let store = self.store.lock().map_err(|_| busy())?;
        Ok(store.notes.iter().find(|note| note.id == id).cloned())
    }

    fn update(&self, id: i64, input: &NoteInput) -> Result<Option<Note>, HttpError> {
        let mut store = self.store.lock().map_err(|_| busy())?;
        for note in store.notes.iter_mut() {
            if note.id == id {
                if let Some(title) = &input.title {
                    note.title = title.clone();
                }
                if let Some(body) = &input.body {
                    note.body = body.clone();
                }
                note.updated_at = now_millis();
                return Ok(Some(note.clone()));
            }
        }
        Ok(None)
    }

    fn delete(&self, id: i64) -> Result<bool, HttpError> {
        let mut store = self.store.lock().map_err(|_| busy())?;
        let before = store.notes.len();
        store.notes.retain(|note| note.id != id);
        Ok(store.notes.len() != before)
    }
}

fn checked_title(title: &str) -> Result<String, HttpError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(HttpError::new(Status::UNPROCESSABLE_ENTITY, "the title is empty"));
    }
    if trimmed.chars().count() > MAX_TITLE {
        return Err(HttpError::new(Status::UNPROCESSABLE_ENTITY, "the title is longer than 120 characters"));
    }
    Ok(trimmed.to_string())
}

fn checked_body(body: &str) -> Result<String, HttpError> {
    if body.len() > MAX_BODY {
        return Err(HttpError::new(Status::UNPROCESSABLE_ENTITY, "the note is longer than 20000 bytes"));
    }
    Ok(body.to_string())
}

fn not_found(id: i64) -> HttpError {
    HttpError::not_found(&format!("no note {}", id))
}

fn build(notes: Notes) -> App {
    let mut app = App::new();
    app.get("/", |_: &Request| Ok(Response::html(PAGE)));
    app.get("/health", |_: &Request| Ok(Response::text("ok")));

    app.path("/api/notes", |api| {
        let list = notes.clone();
        api.get("/", move |_: &Request| Ok(Response::json(&list.list()?)));

        let add = notes.clone();
        api.post("/", move |req: &Request| {
            let input: NoteInput = req.body_as()?;
            let title = checked_title(input.title.as_deref().unwrap_or(""))?;
            let body = checked_body(input.body.as_deref().unwrap_or(""))?;
            let note = add.add(title, body)?;
            Ok(Response::json(&note).with_status(Status::CREATED).with_header("Location", &format!("/api/notes/{}", note.id)))
        });

        let find = notes.clone();
        api.get("/{id}", move |req: &Request| {
            let id = req.path_param_i64("id")?;
            match find.find(id)? {
                Some(note) => Ok(Response::json(&note)),
                None => Err(not_found(id)),
            }
        });

        let update = notes.clone();
        api.patch("/{id}", move |req: &Request| {
            let id = req.path_param_i64("id")?;
            let mut input: NoteInput = req.body_as()?;
            if let Some(title) = &input.title {
                input.title = Some(checked_title(title)?);
            }
            if let Some(body) = &input.body {
                input.body = Some(checked_body(body)?);
            }
            match update.update(id, &input)? {
                Some(note) => Ok(Response::json(&note)),
                None => Err(not_found(id)),
            }
        });

        let delete = notes.clone();
        api.delete("/{id}", move |req: &Request| {
            let id = req.path_param_i64("id")?;
            if delete.delete(id)? { Ok(Response::no_content()) } else { Err(not_found(id)) }
        });
    });

    app.after(|_: &Request, response: Response| {
        response.with_header("X-Content-Type-Options", "nosniff").with_header("Referrer-Policy", "same-origin")
    });
    app
}

fn main() {
    // Before anything starts a thread: from here on SIGTERM and SIGINT wait for `stop_on`.
    let shutdown = match Shutdown::subscribe() {
        Ok(shutdown) => shutdown,
        Err(error) => {
            eprintln!("cannot watch for signals: {}", error);
            std::process::exit(1);
        }
    };
    let port: u16 = match std::env::args().nth(1) {
        Some(text) => match text.parse() {
            Ok(port) => port,
            Err(_) => {
                eprintln!("usage: notepad [port]");
                std::process::exit(2);
            }
        },
        None => 8080,
    };
    let mut app = build(Notes::new());
    app.config(ServerConfig::default());
    let server = match app.serve(vec![Listen::plain(&format!("0.0.0.0:{}", port))]) {
        Ok(server) => server,
        Err(error) => {
            eprintln!("cannot listen on port {}: {}", port, error);
            std::process::exit(1);
        }
    };
    println!("notepad: http://localhost:{}", server.port());
    let stopped = server.stop_on(shutdown);
    println!("notepad stopped in {} ms", stopped.took.as_millis());
}
