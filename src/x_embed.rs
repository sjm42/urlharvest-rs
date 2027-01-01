//! X post URLs and plain-text previews from oEmbed responses.

use std::cell::RefCell;

use html5ever::tokenizer::{
    BufferQueue, CharacterTokens, EndTag, StartTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer,
    states::RawKind,
};
use url::Url;

use crate::{
    html_meta::{TITLE_BYTES, TitleText, bounded_text},
    *,
};

pub(crate) fn oembed_url(input: &str) -> Option<Url> {
    if input.len() > MAX_URL_BYTES {
        return None;
    }
    let url = Url::parse(input).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(
            url.host_str()?,
            "x.com" | "www.x.com" | "mobile.x.com" | "twitter.com" | "www.twitter.com" | "mobile.twitter.com"
        )
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }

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
    let post = format!("https://x.com/i/status/{id}");
    let mut oembed = Url::parse("https://publish.x.com/oembed").expect("valid X oEmbed URL");
    oembed.query_pairs_mut().extend_pairs([
        ("url", post.as_str()),
        ("omit_script", "true"),
        ("hide_thread", "true"),
        ("dnt", "true"),
    ]);
    Some(oembed)
}

#[derive(Deserialize)]
pub(crate) struct XEmbed {
    author_name: Option<String>,
    html: String,
}

impl XEmbed {
    pub(crate) fn title(self) -> Option<String> {
        let prefix = self
            .author_name
            .as_deref()
            .and_then(|author| bounded_text(author, 100))
            .map(|author| format!("{} on X: ", author.trim_end()))
            .unwrap_or_default();
        let text = extract_post(&self.html, TITLE_BYTES - prefix.len())?;
        Some(prefix + &text)
    }
}

struct PostText {
    max_bytes: usize,
    in_embed: bool,
    in_paragraph: bool,
    ignore_raw_text: bool,
    done: bool,
    title: TitleText,
}

impl PostText {
    fn process_token(&mut self, token: Token) -> TokenSinkResult<()> {
        if self.done || self.title.truncated {
            return TokenSinkResult::Continue;
        }
        match token {
            TagToken(tag) if tag.kind == StartTag => match tag.name.as_ref() {
                "blockquote" => {
                    self.in_embed = tag.attrs.iter().any(|attr| {
                        &*attr.name.local == "class"
                            && attr
                                .value
                                .split_ascii_whitespace()
                                .any(|class| class == "twitter-tweet")
                    });
                }
                "p" if self.in_embed => self.in_paragraph = true,
                "br" if self.in_paragraph => self.title.space(),
                "script" => return self.ignore_raw(RawKind::ScriptData),
                "style" | "xmp" | "iframe" | "noembed" | "noframes" => return self.ignore_raw(RawKind::Rawtext),
                "title" | "textarea" => return self.ignore_raw(RawKind::Rcdata),
                "plaintext" => {
                    self.ignore_raw_text = true;
                    return TokenSinkResult::Plaintext;
                }
                _ => {}
            },
            TagToken(tag) if tag.kind == EndTag => {
                self.ignore_raw_text = false;
                if self.in_paragraph && matches!(tag.name.as_ref(), "p" | "blockquote") {
                    self.done = true;
                }
                if &*tag.name == "blockquote" {
                    self.in_embed = false;
                }
            }
            CharacterTokens(text) if self.in_paragraph && !self.ignore_raw_text => {
                self.title.push(&text, self.max_bytes);
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }

    fn ignore_raw(&mut self, kind: RawKind) -> TokenSinkResult<()> {
        self.ignore_raw_text = true;
        TokenSinkResult::RawData(kind)
    }
}

struct PostSink(RefCell<PostText>);

impl TokenSink for PostSink {
    type Handle = ();

    fn process_token(&self, token: Token, _: u64) -> TokenSinkResult<()> {
        self.0.borrow_mut().process_token(token)
    }
}

fn extract_post(html: &str, max_bytes: usize) -> Option<String> {
    let sink = PostSink(RefCell::new(PostText {
        max_bytes,
        in_embed: false,
        in_paragraph: false,
        ignore_raw_text: false,
        done: false,
        title: TitleText::default(),
    }));
    let tokenizer = Tokenizer::new(sink, Default::default());
    let queue = BufferQueue::default();
    let mut offset = 0;
    while offset < html.len() {
        let end = html.floor_char_boundary((offset + 4096).min(html.len()));
        queue.push_back(html[offset..end].into());
        let _ = tokenizer.feed(&queue);
        let state = tokenizer.sink.0.borrow();
        if state.done || state.title.truncated {
            break;
        }
        offset = end;
    }
    tokenizer.end();
    tokenizer.sink.0.into_inner().title.finish()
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
            let oembed = oembed_url(input).unwrap();
            assert_eq!(oembed.scheme(), "https");
            assert_eq!(oembed.host_str(), Some("publish.x.com"));
            assert_eq!(oembed.path(), "/oembed");
            let query: HashMap<_, _> = oembed.query_pairs().collect();
            assert_eq!(query.len(), 4);
            assert_eq!(query["url"], "https://x.com/i/status/123456789");
            for flag in ["omit_script", "hide_thread", "dnt"] {
                assert_eq!(query[flag], "true");
            }
        }
    }

    #[test]
    fn leaves_non_post_urls_to_normal_metadata_fetching() {
        for input in [
            "https://x.com/author",
            "https://x.com/author/status/not-a-post",
            "https://x.com/author/status/",
            "https://x.com.example/author/status/123",
            "https://user:pass@x.com/author/status/123",
            "https://x.com:444/author/status/123",
            "ftp://x.com/author/status/123",
        ] {
            assert!(oembed_url(input).is_none(), "{input}");
        }
    }

    #[test]
    fn formats_the_embedded_post_as_plain_text_without_attribution_or_scripts() {
        let embed: XEmbed = serde_json::from_str(
            r##"{
                "author_name": "A\nPerson",
                "html": "<p>Elsewhere</p><blockquote class='twitter-tweet extra'><p>Fish &amp; <a href='#'>chips</a><br>Lunch<script>ignored</script><textarea>ignored</textarea></p>Attribution</blockquote>"
            }"##,
        )
        .unwrap();
        assert_eq!(embed.title().as_deref(), Some("A Person on X: Fish & chips Lunch"));

        let embed: XEmbed = serde_json::from_str(
            r#"{"html":"<blockquote class='twitter-tweet'><p>Post without an author</p></blockquote>"}"#,
        )
        .unwrap();
        assert_eq!(embed.title().as_deref(), Some("Post without an author"));
    }

    #[test]
    fn bounds_the_unicode_title_including_the_author_and_ellipsis() {
        let embed = XEmbed {
            author_name: Some("é".repeat(200)),
            html: format!(
                "<blockquote class='twitter-tweet'><p>{}</p></blockquote>",
                "🦀".repeat(200)
            ),
        };
        let title = embed.title().unwrap();
        assert!(title.starts_with(&format!("{} on X: 🦀", "é".repeat(50))));
        assert!(title.ends_with("..."));
        assert!(title.len() <= 400);
    }

    #[test]
    fn returns_no_title_when_the_embed_has_no_post_text() {
        let embed = XEmbed {
            author_name: Some("A Person".into()),
            html: "<blockquote class='twitter-tweet'><a href='#'>Attribution only</a></blockquote>".into(),
        };
        assert!(embed.title().is_none());
    }
}
