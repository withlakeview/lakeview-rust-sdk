//! A Live Event run against a real Lakeview: create an event, open it to sign-ups,
//! add a registration, read it, list them, then cancel the event.
//!
//!     LAKEVIEW_BASE_URL=https://lakeview.test/api/v1 cargo run --example live_run
//!
//! With `LAKEVIEW_API_TOKEN` unset it makes a test account and uses that. The Team
//! needs a plan with webinars; the token is never printed.

use lakeview::models::{BroadcastSource, UpdateLiveEventRegistrationMode};
use lakeview::params::{AddLiveEventRegistration, StoreLiveEvent, UpdateLiveEvent};
use lakeview::{Client, Error};

/// A client builder at `LAKEVIEW_BASE_URL`, or at Lakeview's own address without it.
fn builder(token: &str) -> lakeview::ClientBuilder {
    match std::env::var("LAKEVIEW_BASE_URL") {
        Ok(base_url) => Client::builder(token).base_url(base_url),
        Err(_) => Client::builder(token),
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let token = match std::env::var("LAKEVIEW_API_TOKEN") {
        Ok(token) if !token.is_empty() => token,
        _ => {
            let account = builder("").build()?.test_accounts().create().await?;
            println!("test account {} made, expires {}", account.id, account.expires_at);
            account.token.expose().to_owned()
        }
    };
    let lakeview = builder(&token).build()?;
    let events = lakeview.live_events();

    let start = time_in_a_week();
    let event = events.create(&StoreLiveEvent::new(BroadcastSource::Encoder, "Rust SDK live run", start)).await?;
    println!("created {} ({}), ingest given: {}", event.id, event.state, event.ingest.is_some());

    let event = events
        .update(&event.id, &UpdateLiveEvent::new().registration_mode(UpdateLiveEventRegistrationMode::Form))
        .await?;
    println!("opened {} to sign-ups", event.id);

    let person = AddLiveEventRegistration::new("Ada", "Lovelace", "ada@example.com").notify(false);
    let added = events.create_registration(&event.id, &person).await?;
    println!("registered {}, join link given: {}", added.id, !added.join_url.expose().is_empty());

    let read = events.get_registration(&event.id, &added.id).await?;
    println!("read {}: {:?} attended {}", read.id, read.email, read.attended);

    let all = events.registrations(&event.id).all().await?;
    println!("{} registration(s)", all.len());

    let cancelled = events.cancel(&event.id).await?;
    println!("cancelled {} ({})", cancelled.id, cancelled.state);
    Ok(())
}

/// Seven days from now, as an ISO 8601 time in UTC.
fn time_in_a_week() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("the clock is after 1970");
    let days = now.as_secs() / 86_400 + 7;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T15:00:00Z")
}
