//! Bounded HTML metadata extraction without building or walking a DOM.

use html5ever::tokenizer::{
    BufferQueue, CharacterTokens, EndTag, StartTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer,
    states::RawKind,
};
use url::Url;

use crate::*;

// Leave room for an ellipsis in a 400-byte title.
pub(crate) const TITLE_BYTES: usize = 397;
const DESCRIPTION_BYTES: usize = 4096;

#[derive(Debug, Default)]
pub struct HtmlMetadata {
    pub title: Option<String>,
    pub lang: Option<String>,
    pub descr: Option<String>,
}

#[derive(Default)]
struct MetadataState {
    metadata: HtmlMetadata,
    prefer_open_graph: bool,
    active: bool,
    title_seen: bool,
    title: TitleText,
}

#[derive(Default)]
pub(crate) struct TitleText {
    pending_space: bool,
    pub(crate) truncated: bool,
    text: String,
}

impl TitleText {
    pub(crate) fn space(&mut self) {
        self.pending_space = !self.text.is_empty();
    }

    pub(crate) fn push(&mut self, text: &str, max_bytes: usize) {
        if self.truncated {
            return;
        }
        for ch in text.chars() {
            if ch.is_whitespace() {
                self.space();
            } else if !ch.is_control() {
                let needed = ch.len_utf8() + usize::from(self.pending_space);
                if self.text.len() + needed > max_bytes {
                    self.truncated = true;
                    break;
                }
                if self.pending_space {
                    self.text.push(' ');
                    self.pending_space = false;
                }
                self.text.push(ch);
            }
        }
    }

    pub(crate) fn finish(mut self) -> Option<String> {
        if self.text.is_empty() {
            return None;
        }
        if self.truncated {
            self.text.push_str("...");
        }
        Some(self.text)
    }
}

impl MetadataState {
    fn process_token(&mut self, token: Token) -> TokenSinkResult<()> {
        match token {
            TagToken(tag) if tag.kind == StartTag => match tag.name.as_ref() {
                "html" | "body" => {
                    if let Some(attr) = tag.attrs.iter().find(|a| &*a.name.local == "lang") {
                        self.metadata.lang = bounded_text(&attr.value, 128);
                    }
                }
                "meta" => {
                    let name = ["property", "name", "http-equiv"]
                        .iter()
                        .find_map(|name| tag.attrs.iter().find(|a| &*a.name.local == *name));
                    if let Some(name) = name
                        && let Some(attr) = tag.attrs.iter().find(|a| &*a.name.local == "content")
                    {
                        if name.value.eq_ignore_ascii_case("description") {
                            self.metadata.descr = bounded_text(&attr.value, DESCRIPTION_BYTES);
                        } else if self.prefer_open_graph
                            && self.metadata.title.is_none()
                            && name.value.eq_ignore_ascii_case("og:title")
                        {
                            self.metadata.title = instagram_open_graph_title(&attr.value);
                        }
                    }
                }
                "title" => {
                    self.active = !self.title_seen;
                    self.title_seen = true;
                    return TokenSinkResult::RawData(RawKind::Rcdata);
                }
                "script" => return TokenSinkResult::RawData(RawKind::ScriptData),
                "style" | "xmp" | "iframe" | "noembed" | "noframes" => {
                    return TokenSinkResult::RawData(RawKind::Rawtext);
                }
                "textarea" => return TokenSinkResult::RawData(RawKind::Rcdata),
                "plaintext" => return TokenSinkResult::Plaintext,
                _ => {}
            },
            TagToken(tag) if tag.kind == EndTag && &*tag.name == "title" => self.active = false,
            CharacterTokens(text) if self.active => self.title.push(&text, TITLE_BYTES),
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

struct MetadataSink(Cell<MetadataState>);

impl TokenSink for MetadataSink {
    type Handle = ();

    fn process_token(&self, token: Token, _: u64) -> TokenSinkResult<()> {
        let mut state = self.0.take();
        let result = state.process_token(token);
        self.0.set(state);
        result
    }
}

pub(crate) fn bounded_text(text: &str, max_bytes: usize) -> Option<String> {
    let text: String = text
        .chars()
        .filter(|ch| !ch.is_control() || ch.is_whitespace())
        .collect();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let end = text.floor_char_boundary(max_bytes.min(text.len()));
    (end > 0).then(|| text[..end].to_owned())
}

pub fn extract_metadata(body: &str) -> HtmlMetadata {
    parse_metadata(body, false)
}

pub(crate) fn extract_metadata_for_url(body: &str, input: &str) -> HtmlMetadata {
    parse_metadata(body, is_instagram_post(input))
}

fn is_instagram_post(input: &str) -> bool {
    let Ok(url) = Url::parse(input) else {
        return false;
    };
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(
            url.host_str(),
            Some("instagram.com" | "www.instagram.com" | "m.instagram.com")
        )
    {
        return false;
    }

    let mut path = url.path().trim_end_matches('/').split('/').skip(1);
    let shortcode = match (path.next(), path.next(), path.next(), path.next()) {
        (Some("p" | "reel"), Some(shortcode), None, None) => shortcode,
        (Some(profile), Some("p" | "reel"), Some(shortcode), None) if !profile.is_empty() => shortcode,
        _ => return false,
    };
    !shortcode.is_empty()
        && shortcode
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'-' | b'_'))
}

fn instagram_open_graph_title(text: &str) -> Option<String> {
    let mut title = TitleText::default();
    title.push(text, TITLE_BYTES);
    title.finish().filter(|title| {
        !["Instagram", "Instagram photos and videos", "Log in • Instagram"]
            .iter()
            .any(|generic| title.eq_ignore_ascii_case(generic))
    })
}

fn parse_metadata(body: &str, prefer_open_graph: bool) -> HtmlMetadata {
    let sink = MetadataSink(Cell::new(MetadataState {
        prefer_open_graph,
        ..Default::default()
    }));
    let tokenizer = Tokenizer::new(sink, Default::default());
    let queue = BufferQueue::default();
    let mut offset = 0;
    while offset < body.len() {
        let end = body.floor_char_boundary((offset + 4096).min(body.len()));
        queue.push_back(body[offset..end].into());
        let _ = tokenizer.feed(&queue);
        offset = end;
    }
    tokenizer.end();
    let mut state = tokenizer.sink.0.into_inner();
    state.metadata.title = state.metadata.title.or_else(|| state.title.finish());
    state.metadata
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_instagram_post_and_reel_permalinks() {
        for input in [
            "https://www.instagram.com/reel/Dhpk9sMIIq7/?igsh=tracking#fragment",
            "https://www.instagram.com/alex/reel/Dhpk9sMIIq7/",
            "https://instagram.com/p/a-b_C",
            "http://m.instagram.com/alex/p/a-b_C/",
        ] {
            assert!(is_instagram_post(input), "{input}");
        }
        for input in [
            "https://instagram.com/alex/",
            "https://instagram.com/stories/alex/123/",
            "https://instagram.com/reel/",
            "https://instagram.com/p/a%20b/",
            "https://instagram.com/p/a-b_C/extra",
            "https://instagram.com.example/reel/Dhpk9sMIIq7/",
            "ftp://instagram.com/p/a-b_C",
        ] {
            assert!(!is_instagram_post(input), "{input}");
        }
    }

    #[test]
    fn instagram_prefers_the_first_useful_open_graph_title_and_keeps_other_metadata() {
        let body = "<html lang='en'><title>Page title</title>\
            <script>\"<meta property='og:title' content='Fake'>\"</script>\
            <meta property='og:title' content='Instagram'>\
            <meta name='description' content='Fireworks &amp; friends'>\
            <meta property='OG:TITLE' content='Alex on Instagram: &quot;Fireworks &amp; friends&quot;'>\
            <meta property='og:title' content='Later title'>";
        let metadata = extract_metadata_for_url(body, "https://www.instagram.com/reel/a-b_C/");
        assert_eq!(
            metadata.title.as_deref(),
            Some("Alex on Instagram: \"Fireworks & friends\"")
        );
        assert_eq!(metadata.lang.as_deref(), Some("en"));
        assert_eq!(metadata.descr.as_deref(), Some("Fireworks & friends"));

        for input in ["https://example.com/p/a-b_C", "https://instagram.com/alex/"] {
            let metadata = extract_metadata_for_url(body, input);
            assert_eq!(metadata.title.as_deref(), Some("Page title"));
        }
    }

    #[test]
    fn instagram_falls_back_to_the_html_title_when_open_graph_is_missing_or_generic() {
        let input = "https://instagram.com/p/a-b_C";
        for meta in [
            "",
            "<meta property='og:title' content='  '>",
            "<meta property='og:title' content='Instagram'>",
            "<meta property='og:title' content='instagram photos and videos'>",
            "<meta property='og:title' content='Log in • Instagram'>",
        ] {
            let metadata = extract_metadata_for_url(&format!("<title>Page title</title>{meta}"), input);
            assert_eq!(metadata.title.as_deref(), Some("Page title"), "{meta}");
        }
    }

    #[test]
    fn bounds_instagram_open_graph_titles_without_splitting_unicode() {
        let body = format!("<meta property='og:title' content='{}'>", "🦀".repeat(200));
        let metadata = extract_metadata_for_url(&body, "https://instagram.com/p/a-b_C");
        assert_eq!(metadata.title.unwrap(), "🦀".repeat(99) + "...");
    }

    #[test]
    fn extracts_metadata_with_entities_and_ignores_fake_tags() {
        let metadata = extract_metadata(
            "<html lang='fi'><meta name='description' content='Fish &amp; chips'>\
             <!-- <title>fake</title> --><script>'<title>fake</title>'</script>\
             <TITLE> Fish &amp;\n chips </TITLE>",
        );
        assert_eq!(metadata.title.as_deref(), Some("Fish & chips"));
        assert_eq!(metadata.lang.as_deref(), Some("fi"));
        assert_eq!(metadata.descr.as_deref(), Some("Fish & chips"));
    }

    #[test]
    fn handles_unicode_opengraph_and_deep_nesting_without_a_dom() {
        let html = format!(
            "<meta property='og:image' content='x'><meta property='og:imageé' content='x'>{}<title>safe</title>{}",
            "<div>".repeat(10_000),
            "</div>".repeat(10_000)
        );
        assert_eq!(extract_metadata(&html).title.as_deref(), Some("safe"));
    }

    #[test]
    fn bounds_unicode_metadata_and_handles_partial_pages_and_chunk_boundaries() {
        let metadata = extract_metadata(&format!(
            "<html lang='{}'><meta name='description' content='{}'><title>{}",
            "é".repeat(100),
            "é".repeat(3000),
            "é".repeat(1000)
        ));
        assert!(metadata.lang.unwrap().len() <= 128);
        assert!(metadata.descr.unwrap().len() <= DESCRIPTION_BYTES);
        let title = metadata.title.unwrap();
        assert!(title.len() <= 400);
        assert!(title.ends_with("..."));
        for padding in 4080..4100 {
            assert_eq!(
                extract_metadata(&format!("{}<title>A &amp; B</title>", " ".repeat(padding)))
                    .title
                    .as_deref(),
                Some("A & B")
            );
        }
        assert_eq!(extract_metadata("<title>partial").title.as_deref(), Some("partial"));
        assert!(extract_metadata("<body>no title").title.is_none());
    }
}
