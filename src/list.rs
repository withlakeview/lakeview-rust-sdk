//! Lists: a stream of items over the API's pages.

use crate::http::{ApiRequest, BoxFuture};
use crate::wire::FromWire;
use crate::{Client, Error};
use futures_core::Stream;
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::pin::Pin;
use std::task::{Context, Poll};

type Batch<T> = Result<(Vec<T>, Option<Next<T>>), Error>;
/// How to ask for the page after this one.
struct Next<T>(Box<dyn FnOnce() -> BoxFuture<'static, Batch<T>> + Send>);

enum State<T> {
    Idle(Option<Next<T>>),
    Loading(BoxFuture<'static, Batch<T>>),
}

/// Every item of a list, as a [`Stream`] that asks the API for pages as it goes.
///
/// Use it with any stream adapter, or with the two methods here, which need none:
///
/// ```no_run
/// # async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
/// let mut rows = lakeview.stats().daily_rows();
/// while let Some(row) = rows.next().await {
///     println!("{}", row?.date);
/// }
/// let videos = lakeview.videos().list().all().await?;
/// # Ok(())
/// # }
/// ```
///
/// A list read by cursor (the stats rows) arrives page by page. A list read by page
/// number (Videos, Folders, Live Streams, Screenings, webhook history) can shift
/// while it is read, so it is read whole before the first item arrives: an item
/// seen twice is kept once, and a list that got shorter is read again.
///
/// After an error the stream ends.
#[must_use = "a list does nothing until it is read"]
pub struct ListStream<T> {
    ready: VecDeque<T>,
    state: State<T>,
}

// Nothing here is pinned in place: items are moved out of a queue and the futures are boxed.
impl<T> Unpin for ListStream<T> {}

impl<T> std::fmt::Debug for ListStream<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListStream").field("ready", &self.ready.len()).finish_non_exhaustive()
    }
}

impl<T> ListStream<T> {
    fn starting_with(first: Next<T>) -> Self {
        Self { ready: VecDeque::new(), state: State::Idle(Some(first)) }
    }

    /// The next item, or `None` at the end of the list.
    pub async fn next(&mut self) -> Option<Result<T, Error>> {
        std::future::poll_fn(|cx| Pin::new(&mut *self).poll_next(cx)).await
    }

    /// Reads the list to its end.
    pub async fn all(mut self) -> Result<Vec<T>, Error> {
        let mut items = Vec::new();
        while let Some(item) = self.next().await {
            items.push(item?);
        }
        Ok(items)
    }
}

impl<T> Stream for ListStream<T> {
    type Item = Result<T, Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            if let Some(item) = self.ready.pop_front() {
                return Poll::Ready(Some(Ok(item)));
            }
            match &mut self.state {
                State::Idle(next) => match next.take() {
                    Some(next) => self.state = State::Loading((next.0)()),
                    None => return Poll::Ready(None),
                },
                State::Loading(loading) => match loading.as_mut().poll(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(Ok((items, next))) => {
                        self.ready.extend(items);
                        self.state = State::Idle(next);
                    }
                    Poll::Ready(Err(error)) => {
                        self.state = State::Idle(None);
                        return Poll::Ready(Some(Err(error)));
                    }
                },
            }
        }
    }
}

fn paging(message: &str, retryable: bool) -> Error {
    Error::ListPaging { message: message.to_owned(), retryable }
}

fn missing(field: &str, status: u16) -> Error {
    Error::MissingField { field: field.to_owned(), status }
}

/// A page-numbered list.
pub(crate) fn pages<T: FromWire + Send + 'static>(client: Client, request: ApiRequest) -> ListStream<T> {
    let client = client.traced();
    ListStream::starting_with(Next(Box::new(move || {
        Box::pin(async move { Ok((read_pages(&client, &request).await?, None)) })
    })))
}

/// One page of a page-numbered list.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Page<T> {
    /// The items of this page.
    pub items: Vec<T>,
    /// This page's number, from 1.
    pub current_page: u32,
    /// The number of the last page.
    pub last_page: u32,
    /// How many items the whole list has.
    pub total: u64,
    /// The page's whole `meta`, for the keys only some lists send.
    pub meta: serde_json::Map<String, Value>,
}

fn page_request(request: &ApiRequest, page: u32) -> ApiRequest {
    let mut query = request.query.clone();
    query.push(("page".to_owned(), page.to_string()));
    ApiRequest::new(request.method, request.path.clone()).query(query)
}

pub(crate) async fn read_page<T: FromWire>(client: &Client, request: &ApiRequest, page: u32) -> Result<Page<T>, Error> {
    let (raw, answer) = raw_page(client, request, page).await?;
    let items = raw.items.iter().map(|item| answer.item(item)).collect::<Result<_, _>>()?;
    Ok(Page { items, current_page: page, last_page: raw.last_page, total: raw.total, meta: raw.meta })
}

async fn raw_page(
    client: &Client,
    request: &ApiRequest,
    page: u32,
) -> Result<(Page<Value>, crate::http::ApiResponse), Error> {
    let answer = client.send(page_request(request, page)).await?;
    let meta = answer.meta().cloned().unwrap_or_default();
    let number = |key: &str| meta.get(key).and_then(Value::as_u64).ok_or_else(|| missing(key, answer.status));
    let last_page = u32::try_from(number("last_page")?).unwrap_or(u32::MAX);
    let total = number("total")?;
    let items = answer.items()?.to_vec();
    Ok((Page { items, current_page: page, last_page, total, meta }, answer))
}

/// How many times a list that keeps getting shorter is read before giving up.
const MAX_READS: u32 = 3;

async fn read_pages<T: FromWire>(client: &Client, request: &ApiRequest) -> Result<Vec<T>, Error> {
    let mut reads = 0;
    'read: loop {
        reads += 1;
        // Raw items with their ids, so a repeat can be dropped before anything is decoded.
        let mut items: Vec<(Option<String>, Value, usize)> = Vec::new();
        let mut answers = Vec::new();
        let mut highest_total = 0;
        let mut first_last_page = 1;
        let mut page = 1;
        loop {
            let (raw, answer) = raw_page(client, request, page).await?;
            // Items were deleted while reading: pages shifted down, so some were skipped.
            if raw.total < highest_total {
                if reads == MAX_READS {
                    return Err(paging("it kept getting shorter while it was read", true));
                }
                continue 'read;
            }
            highest_total = raw.total;
            if page == 1 {
                first_last_page = raw.last_page;
            }
            if raw.items.is_empty() && page < raw.last_page {
                return Err(paging("a page before the last one is empty", false));
            }
            for item in raw.items {
                let id = item.get("id").and_then(Value::as_str).map(str::to_owned);
                // An item pushed onto a later page by a new one is seen twice; keep the later place.
                if id.is_some() {
                    items.retain(|(seen, _, _)| *seen != id);
                }
                items.push((id, item, answers.len()));
            }
            answers.push(answer);
            if page >= raw.last_page {
                break 'read items.iter().map(|(_, item, from)| answers[*from].item(item)).collect();
            }
            if page >= first_last_page.saturating_mul(2) {
                return Err(paging("it kept growing while it was read", true));
            }
            page += 1;
        }
    }
}

/// A cursor list.
pub(crate) fn cursor<T: FromWire + Send + 'static>(client: Client, request: ApiRequest) -> ListStream<T> {
    ListStream::starting_with(cursor_page(client.traced(), request, None, HashSet::new()))
}

fn cursor_page<T: FromWire + Send + 'static>(
    client: Client,
    request: ApiRequest,
    cursor: Option<String>,
    mut followed: HashSet<String>,
) -> Next<T> {
    Next(Box::new(move || {
        Box::pin(async move {
            let mut query = request.query.clone();
            query.extend(cursor.map(|cursor| ("cursor".to_owned(), cursor)));
            let answer = client.send(ApiRequest::new(request.method, request.path.clone()).query(query)).await?;
            let items = answer.many()?;
            let next = match answer.meta().and_then(|meta| meta.get("next_cursor")) {
                None => return Err(missing("next_cursor", answer.status)),
                Some(Value::Null) => None,
                Some(Value::String(next)) if !next.is_empty() && followed.insert(next.clone()) => Some(next.clone()),
                // Following it would never end, or would read the same page again.
                Some(_) => return Err(paging("the API sent an empty cursor or one already followed", false)),
            };
            Ok((items, next.map(|next| cursor_page(client, request, Some(next), followed))))
        })
    }))
}
