//! A run against a real Lakeview: create, upload, read, list, reprocess, delete.
//!
//!     LAKEVIEW_BASE_URL=https://lakeview.test/api/v1 cargo run --example real_run -- clip.mp4
//!
//! With `LAKEVIEW_API_TOKEN` unset it makes a test account and uses that; the token
//! is never printed.

use lakeview::models::OperationStatus;
use lakeview::params::CreateVideo;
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
    let mut args = std::env::args().skip(1);
    let file = args.next().expect("pass the path of a small video file, then its content type");
    let content_type = args.next().expect("pass the file's content type after its path, such as video/mp4");
    let token = match std::env::var("LAKEVIEW_API_TOKEN") {
        Ok(token) if !token.is_empty() => token,
        _ => {
            let account = builder("").build()?.test_accounts().create().await?;
            println!("test account {} made, expires {}", account.id, account.expires_at);
            account.token.expose().to_owned()
        }
    };
    let lakeview = builder(&token).build()?;

    let created = lakeview.videos().create(&CreateVideo::new("Rust SDK real run")).await?;
    println!("created {} ({})", created.id, created.status);

    let upload = lakeview
        .uploads()
        .start(&file, content_type)
        .on_progress(|progress| {
            println!("uploaded part {}/{}", progress.parts_completed, progress.total_parts);
        })
        .await?;
    let video_id = upload.video.id;
    println!("uploaded {video_id}, session {}", upload.session_id);

    let video = lakeview.videos().get(&video_id).await?;
    println!("read {}: {} ({})", video.id, video.title, video.status);

    let videos = lakeview.videos().list().all().await?;
    println!("listed {} videos, uploaded one among them: {}", videos.len(), videos.iter().any(|v| v.id == video_id));

    // Reprocessing is refused until the first processing has ended, so wait for that first.
    let mut status = video.status.to_string();
    for _ in 0..90 {
        if status != "processing" && status != "pending" && status != "uploading" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        status = lakeview.videos().get(&video_id).await?.status.to_string();
    }
    println!("video is {status}");
    match lakeview.videos().reprocess(&video_id).await {
        Ok(operation) => {
            println!("operation {} ({}) is {}", operation.id, operation.r#type, operation.status);
            let mut operation = operation;
            for _ in 0..120 {
                if !matches!(operation.status, OperationStatus::Queued | OperationStatus::Running) {
                    break;
                }
                let seconds = operation.poll_after_seconds.unwrap_or(2).max(1) as u64;
                tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
                operation = lakeview.operations().get(&operation.id).await?;
            }
            println!("operation {} ended {}", operation.id, operation.status);
        }
        Err(error) => println!("reprocess refused: {error}"),
    }

    lakeview.videos().delete(&video_id).await?;
    lakeview.videos().delete(&created.id).await?;
    match lakeview.videos().get(&video_id).await {
        Err(Error::Api(api)) => println!("deleted; reading it again: {} ({})", api.kind.as_str(), api.status),
        other => println!("deleted, but reading it again gave {:?}", other.map(|v| v.status)),
    }
    Ok(())
}
