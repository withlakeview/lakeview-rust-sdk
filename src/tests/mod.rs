//! The tests, and the fake transport and sleep they share.

mod behaviour;
mod checks;
mod conformance;
mod spec;

use crate::http::{Body, BoxFuture, HttpRequest, HttpResponse, NoAnswer, Sleeper, Target, Transport};
use crate::Client;
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(crate) const BASE_URL: &str = "https://api.example.test/api/v1";
pub(crate) const TOKEN: &str = "test-token";

/// A request the SDK sent, as the fake transport saw it.
#[derive(Debug, Clone)]
pub(crate) struct Sent {
    pub target: Target,
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
}

impl Sent {
    /// A header's value; names ignore case.
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str())
    }

    pub(crate) fn is_api(&self) -> bool {
        self.target == Target::Api
    }

    pub(crate) fn trace_id(&self) -> &str {
        self.header("X-Trace-Id").unwrap_or_default()
    }
}

/// One piece of a faked body.
pub(crate) enum Piece {
    Bytes(Vec<u8>),
    /// The connection drops here.
    Drop,
    /// No further byte arrives, and the connection stays open.
    Hang,
    /// Runs when the SDK asks for the next piece, to look at the disk mid-download.
    Look(Box<dyn FnOnce() + Send>),
}

/// The answer the fake transport gives to one request.
pub(crate) enum Answer {
    Reply { status: u16, headers: Vec<(String, String)>, body: Vec<Piece> },
    NoAnswer,
}

impl Answer {
    pub(crate) fn text(status: u16, body: &str) -> Self {
        Self::Reply { status, headers: Vec::new(), body: vec![Piece::Bytes(body.as_bytes().to_vec())] }
    }

    pub(crate) fn json(status: u16, body: Value) -> Self {
        Self::text(status, &body.to_string())
    }

    pub(crate) fn empty(status: u16) -> Self {
        Self::Reply { status, headers: Vec::new(), body: Vec::new() }
    }

    pub(crate) fn header(mut self, name: &str, value: &str) -> Self {
        if let Self::Reply { headers, .. } = &mut self {
            headers.push((name.to_ascii_lowercase(), value.to_owned()));
        }
        self
    }

    /// Replaces the body with these pieces.
    pub(crate) fn pieces(mut self, pieces: Vec<Piece>) -> Self {
        if let Self::Reply { body, .. } = &mut self {
            *body = pieces;
        }
        self
    }
}

/// What the SDK did, in order.
#[derive(Debug, Clone)]
pub(crate) enum Event {
    Request(Sent),
    Sleep(Duration),
}

#[derive(Default)]
struct Script {
    answers: VecDeque<Answer>,
    events: Vec<Event>,
}

/// The fake transport and the fake sleep of one test. Clones share one script.
#[derive(Clone, Default)]
pub(crate) struct Fake(Arc<Mutex<Script>>);

impl Fake {
    pub(crate) fn new(answers: Vec<Answer>) -> Self {
        Self(Arc::new(Mutex::new(Script { answers: answers.into(), events: Vec::new() })))
    }

    /// A client at the conformance address and token, over this fake.
    pub(crate) fn client(&self) -> Client {
        Client::over(BASE_URL, TOKEN, Box::new(self.clone()), Box::new(self.clone()))
    }

    pub(crate) fn events(&self) -> Vec<Event> {
        self.0.lock().unwrap().events.clone()
    }

    pub(crate) fn requests(&self) -> Vec<Sent> {
        let sent = |event| {
            if let Event::Request(sent) = event {
                Some(sent)
            } else {
                None
            }
        };
        self.events().into_iter().filter_map(sent).collect()
    }

    pub(crate) fn sleeps(&self) -> Vec<Duration> {
        let slept = |event| {
            if let Event::Sleep(time) = event {
                Some(time)
            } else {
                None
            }
        };
        self.events().into_iter().filter_map(slept).collect()
    }

    /// How many answers were never asked for.
    pub(crate) fn left_over(&self) -> usize {
        self.0.lock().unwrap().answers.len()
    }
}

struct FakeBody(VecDeque<Piece>);

impl Body for FakeBody {
    fn chunk(&mut self) -> BoxFuture<'_, Result<Option<Vec<u8>>, NoAnswer>> {
        Box::pin(async move {
            loop {
                match self.0.pop_front() {
                    Some(Piece::Bytes(bytes)) => return Ok(Some(bytes)),
                    Some(Piece::Drop) => return Err(NoAnswer("the connection dropped".to_owned())),
                    Some(Piece::Hang) => std::future::pending::<()>().await,
                    Some(Piece::Look(look)) => look(),
                    None => return Ok(None),
                }
            }
        })
    }
}

impl Transport for Fake {
    fn send(&self, request: HttpRequest) -> BoxFuture<'_, Result<HttpResponse, NoAnswer>> {
        let sent = Sent {
            target: request.target,
            method: request.method.to_owned(),
            url: request.url,
            headers: request.headers.into_iter().map(|(name, value)| (name.to_owned(), value)).collect(),
            body: request.body,
        };
        let mut script = self.0.lock().unwrap();
        script.events.push(Event::Request(sent));
        // A request past the script gets no answer; the test then sees one request too many.
        let answer = script.answers.pop_front().unwrap_or(Answer::NoAnswer);
        Box::pin(async move {
            match answer {
                Answer::Reply { status, headers, body } => {
                    Ok(HttpResponse { status, headers, body: Box::new(FakeBody(body.into())) })
                }
                Answer::NoAnswer => Err(NoAnswer("connection refused".to_owned())),
            }
        })
    }
}

impl Sleeper for Fake {
    fn sleep(&self, time: Duration) -> BoxFuture<'_, ()> {
        self.0.lock().unwrap().events.push(Event::Sleep(time));
        Box::pin(async {})
    }
}

/// Whether two JSON values are the same, numbers compared by value: `4` is `4.0`.
pub(crate) fn same_json(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y || x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_json(x, y)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(key, value)| y.get(key).is_some_and(|other| same_json(value, other)))
        }
        _ => a == b,
    }
}

/// A Video resource the decoder accepts, from the conformance cases.
pub(crate) fn video_json(id: &str) -> Value {
    let mut video = case_response("paths/plain", 0)["data"].clone();
    video["id"] = Value::String(id.to_owned());
    video
}

/// One conformance case, by its id.
pub(crate) fn case(id: &str) -> Value {
    let file = format!("{}.json", id.split('/').next().unwrap_or_default());
    load_cases(&file).into_iter().find(|case| case["id"] == id).unwrap_or_else(|| panic!("no case {id} in {file}"))
}

/// The JSON a conformance case answers its exchange number `index` with.
pub(crate) fn case_response(id: &str, index: usize) -> Value {
    case(id)["exchanges"][index]["response"]["json"].clone()
}

pub(crate) fn load_cases(file: &str) -> Vec<Value> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/cases").join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
