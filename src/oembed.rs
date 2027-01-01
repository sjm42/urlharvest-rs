//! Canonical oEmbed requests and YouTube video titles.

use std::borrow::Cow;

use url::Url;

use crate::{
    html_meta::{TITLE_BYTES, TitleText},
    *,
};

pub(crate) enum OEmbedRequest {
    X(Url),
    YouTube(Url),
}

impl OEmbedRequest {
    pub(crate) fn for_url(input: &str) -> Option<Self> {
        if input.len() > MAX_URL_BYTES {
            return None;
        }
        let url = Url::parse(input).ok()?;
        if !matches!(url.scheme(), "http" | "https")
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return None;
        }

        let request = match url.host_str()? {
            "x.com" | "www.x.com" | "mobile.x.com" | "twitter.com" | "www.twitter.com" | "mobile.twitter.com" => {
                Self::X(request_url(
                    "https://publish.x.com/oembed?omit_script=true&hide_thread=true&dnt=true",
                    &x_post_url(&url)?,
                ))
            }
            "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtu.be" => Self::YouTube(
                request_url("https://www.youtube.com/oembed?format=json", &youtube_video_url(&url)?),
            ),
            _ => return None,
        };
        Some(request)
    }
}

fn request_url(endpoint: &str, target: &str) -> Url {
    let mut url = Url::parse(endpoint).expect("valid oEmbed endpoint");
    url.query_pairs_mut().append_pair("url", target);
    url
}

fn x_post_url(url: &Url) -> Option<String> {
    let (account, path) = url.path().strip_prefix('/')?.split_once('/')?;
    if account.is_empty() || !account.bytes().all(|ch| ch.is_ascii_alphanumeric() || ch == b'_') {
        return None;
    }
    let path = if account == "i" {
        path.strip_prefix("web/").unwrap_or(path)
    } else {
        path
    };
    let id = path.strip_prefix("status/")?.split('/').next()?;
    if !id.bytes().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let id: u64 = id.parse().ok()?;
    Some(format!("https://x.com/i/status/{id}"))
}

fn youtube_video_url(url: &Url) -> Option<String> {
    let path = url.path().strip_prefix('/')?.trim_end_matches('/');
    let id = if url.host_str() == Some("youtu.be") {
        Cow::Borrowed(path)
    } else if path == "watch" {
        url.query_pairs().find(|(key, _)| key == "v")?.1
    } else {
        let (kind, id) = path.split_once('/')?;
        match kind {
            "shorts" | "live" | "embed" => Cow::Borrowed(id),
            _ => return None,
        }
    };
    if id.len() != 11
        || !id
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'-' | b'_'))
    {
        return None;
    }
    Some(format!("https://www.youtube.com/watch?v={id}"))
}

#[derive(Deserialize)]
pub(crate) struct YouTubeEmbed {
    title: Option<String>,
}

impl YouTubeEmbed {
    pub(crate) fn title(self) -> Option<String> {
        let mut title = TitleText::default();
        title.push(&self.title?, TITLE_BYTES);
        title.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_supported_x_and_twitter_post_urls() {
        for input in [
            "https://x.com/author/status/123456789?s=20#fragment",
            "https://mobile.twitter.com/author/status/123456789/photo/1",
            "https://www.twitter.com/author/status/123456789",
            "https://x.com/i/status/123456789",
            "https://x.com/i/web/status/123456789",
        ] {
            let Some(OEmbedRequest::X(url)) = OEmbedRequest::for_url(input) else {
                panic!("expected X oEmbed request for {input}");
            };
            assert_eq!(url.scheme(), "https");
            assert_eq!(url.host_str(), Some("publish.x.com"));
            assert_eq!(url.path(), "/oembed");
            let query: HashMap<_, _> = url.query_pairs().collect();
            assert_eq!(query.len(), 4);
            assert_eq!(query["url"], "https://x.com/i/status/123456789");
            for flag in ["omit_script", "hide_thread", "dnt"] {
                assert_eq!(query[flag], "true");
            }
        }
    }

    #[test]
    fn canonicalizes_supported_youtube_video_urls() {
        for input in [
            "https://www.youtube.com/watch?list=PLexample&v=Abc12_def-3&t=25#fragment",
            "https://youtu.be/Abc12_def-3?si=tracking",
            "https://youtube.com/shorts/Abc12_def-3",
            "https://m.youtube.com/live/Abc12_def-3",
            "https://www.youtube.com/embed/Abc12_def-3/",
            "https://music.youtube.com/watch?v=Abc12_def-3",
        ] {
            let Some(OEmbedRequest::YouTube(url)) = OEmbedRequest::for_url(input) else {
                panic!("expected YouTube oEmbed request for {input}");
            };
            assert_eq!(url.scheme(), "https");
            assert_eq!(url.host_str(), Some("www.youtube.com"));
            assert_eq!(url.path(), "/oembed");
            let query: HashMap<_, _> = url.query_pairs().collect();
            assert_eq!(query.len(), 2);
            assert_eq!(query["url"], "https://www.youtube.com/watch?v=Abc12_def-3");
            assert_eq!(query["format"], "json");
        }
    }

    #[test]
    fn leaves_unrecognized_urls_to_normal_metadata_fetching() {
        for input in [
            "https://x.com/author",
            "https://x.com/author/status/not-a-post",
            "https://x.com/author/status/",
            "https://x.com.example/author/status/123",
            "https://user:pass@x.com/author/status/123",
            "https://x.com:444/author/status/123",
            "ftp://x.com/author/status/123",
            "https://youtube.com/playlist?list=PLexample",
            "https://youtube.com/watch?v=too-short",
            "https://youtube.com/watch?v=Abc12!def-3",
            "https://youtube.com.example/watch?v=Abc12_def-3",
            "https://user:pass@youtube.com/watch?v=Abc12_def-3",
            "https://youtube.com:444/watch?v=Abc12_def-3",
            "https://youtu.be/Abc12_def-3/other",
        ] {
            assert!(OEmbedRequest::for_url(input).is_none(), "{input}");
        }
    }

    #[test]
    fn normalizes_and_bounds_the_youtube_video_title() {
        let embed: YouTubeEmbed = serde_json::from_str(
            r#"{"title":"  Fish & chips\nLunch\u0001  ","author_name":"A Person","html":"<iframe></iframe>"}"#,
        )
        .unwrap();
        assert_eq!(embed.title().as_deref(), Some("Fish & chips Lunch"));

        let embed = YouTubeEmbed {
            title: Some("🦀".repeat(200)),
        };
        let title = embed.title().unwrap();
        assert_eq!(title, "🦀".repeat(99) + "...");
        assert!(title.len() <= 400);
    }

    #[test]
    fn returns_no_title_for_missing_or_blank_youtube_titles() {
        for response in [r#"{"html":"<iframe></iframe>"}"#, r#"{"title":"  \u0001 "}"#] {
            let embed: YouTubeEmbed = serde_json::from_str(response).unwrap();
            assert!(embed.title().is_none());
        }
    }
}
