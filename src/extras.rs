//! The calls that are not one plain request each: caption files, single pages and
//! the shorthands the other SDKs have.

use crate::generated::models::{Asset, Folder, Video};
use crate::generated::params::{FoldersListQuery, VideosListQuery};
use crate::generated::resources::{Assets, Folders, Screenings, Videos};
use crate::http::ApiRequest;
use crate::list::{read_page, ListStream, Page};
use crate::wire::enc;
use crate::Error;

/// A request for one resource with these related resources in the same answer.
fn with_include(path: String, include: &[&str]) -> ApiRequest {
    let request = ApiRequest::new("GET", path);
    if include.is_empty() {
        return request;
    }
    request.query(vec![("include".to_owned(), include.join(","))])
}

/// A `multipart/form-data` body of text fields and one file.
fn form(fields: &[(&str, &str)], file_name: &str, file: &[u8]) -> (String, Vec<u8>) {
    let boundary = format!("lakeview-{}", crate::trace::ulid());
    let mut body = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes(),
        );
    }
    // A quote or line break in the name would end the header early.
    let file_name: String = file_name.chars().map(|c| if matches!(c, '"' | '\r' | '\n') { '_' } else { c }).collect();
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (boundary, body)
}

impl Assets<'_> {
    /// Attaches a caption file to a Video. `file` is the content of a WebVTT or SRT
    /// file, and `language` its language code.
    pub async fn attach(&self, video_id: &str, language: &str, file: &[u8], file_name: &str) -> Result<Asset, Error> {
        let (boundary, body) = form(&[("language", language)], file_name, file);
        let request = ApiRequest::new("POST", format!("/videos/{}/assets", enc(video_id))).multipart(boundary, body);
        self.client.send(request).await?.one()
    }

    /// Replaces a caption with a WebVTT or SRT file. The language and track stay.
    pub async fn update(&self, asset_id: &str, file: &[u8], file_name: &str) -> Result<Asset, Error> {
        // PHP-style method override is not needed: the API takes the form on PUT.
        let (boundary, body) = form(&[], file_name, file);
        let request = ApiRequest::new("PUT", format!("/assets/{}", enc(asset_id))).multipart(boundary, body);
        self.client.send(request).await?.one()
    }
}

impl Folders<'_> {
    /// A Folder with related resources in the same answer: `subfolders`, `videos`,
    /// `parent`. Each one asked for fills the field of that name; the others stay empty.
    pub async fn get_with_include(&self, folder_id: &str, include: &[&str]) -> Result<Folder, Error> {
        self.client.send(with_include(format!("/folders/{}", enc(folder_id)), include)).await?.one()
    }

    /// The Folders that are in no other Folder.
    pub fn top_level(&self) -> ListStream<Folder> {
        self.list_with(&FoldersListQuery::new().parent_id("null"))
    }

    /// The Folders directly inside this one.
    pub fn inside(&self, folder_id: &str) -> ListStream<Folder> {
        self.list_with(&FoldersListQuery::new().parent_id(folder_id))
    }
}

impl Videos<'_> {
    /// A Video with related resources in the same answer: `renditions`, `assets`,
    /// `audio_tracks`, `latest_processing_job`, `folder`. Each one asked for fills the
    /// field of that name; the others stay empty.
    ///
    /// ```no_run
    /// # async fn run(lakeview: lakeview::Client) -> Result<(), lakeview::Error> {
    /// let video = lakeview.videos().get_with_include("vid-1", &["renditions", "assets"]).await?;
    /// println!("{} renditions", video.renditions.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_with_include(&self, video_id: &str, include: &[&str]) -> Result<Video, Error> {
        self.client.send(with_include(format!("/videos/{}", enc(video_id)), include)).await?.one()
    }

    /// One page of Videos, with the list's totals, for showing a page at a time.
    /// [`Videos::list`] reads every page.
    pub async fn page(&self, page: u32, query: &VideosListQuery) -> Result<Page<Video>, Error> {
        let request = ApiRequest::new("GET", "/videos".to_owned()).query(query.to_query());
        read_page(self.client, &request, page.max(1)).await
    }
}

impl Screenings<'_> {
    /// Revokes an HLS link of a Screening. An HLS link is a watch link, so this is
    /// the same call as revoking one.
    pub async fn revoke_hls_link(&self, hls_link_id: &str) -> Result<(), Error> {
        self.client.videos().revoke_watch_link(hls_link_id).await
    }
}
