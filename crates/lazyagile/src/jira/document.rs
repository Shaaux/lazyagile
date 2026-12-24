use jiff::Timestamp;
use serde_json::Value;

use crate::document::{DocumentLine, Look, Piece};

const NOT_SHOWN: &str = "[something that only Jira can show]";

pub(super) fn read_document(document: &Value) -> Vec<DocumentLine> {
    let mut reader = Reader::default();
    for node in children(document) {
        if !reader.lines.is_empty() {
            reader.lines.push(DocumentLine::default());
        }
        reader.read_block(node);
    }
    reader.lines
}

pub(super) fn plain_text(document: &Value) -> String {
    let lines = read_document(document);
    let pieces = lines.iter().map(|line| {
        let texts = line.pieces.iter().map(|piece| piece.text.as_str());
        texts.collect::<String>()
    });
    let texts: Vec<_> = pieces.filter(|text| !text.is_empty()).collect();
    texts.join(" ")
}

#[derive(Default)]
struct Reader {
    lines: Vec<DocumentLine>,
    bars: usize,
    indent: usize,
    next_marker: String,
}

impl Reader {
    fn read_block(&mut self, node: &Value) {
        match kind(node) {
            "paragraph" | "taskItem" | "decisionItem" => self.push_inline(children(node)),
            "heading" => {
                let mut lines = inline_lines(children(node));
                for piece in lines.iter_mut().flatten() {
                    piece.look = Look::Bold;
                }
                self.push_lines(lines);
            }
            "bulletList" => self.read_list(node, |_| "• ".into()),
            "decisionList" => self.read_list(node, |_| "✓ ".into()),
            "orderedList" => {
                let mut number = node["attrs"]["order"].as_u64().unwrap_or(1);
                self.read_list(node, |_| {
                    number += 1;
                    format!("{}. ", number - 1)
                });
            }
            "taskList" => self.read_list(node, |task| {
                match (kind(task), task["attrs"]["state"].as_str()) {
                    ("taskList", _) => "  ".into(),
                    (_, Some("DONE")) => "[x] ".into(),
                    _ => "[ ] ".into(),
                }
            }),
            "listItem" | "mediaSingle" | "mediaGroup" => self.read_blocks(children(node)),
            "blockquote" | "panel" => self.read_beside_bar(children(node)),
            "expand" | "nestedExpand" => {
                let title = node["attrs"]["title"].as_str().unwrap_or_default();
                self.push(vec![Piece::new(title, Look::Bold)]);
                self.read_beside_bar(children(node));
            }
            "codeBlock" => {
                let code: String = children(node).iter().filter_map(text).collect();
                for line in code.lines() {
                    let line = line.replace('\t', "    ");
                    self.push(vec![Piece::new(&line, Look::Plain)]);
                    if let Some(line) = self.lines.last_mut() {
                        line.keeps_spaces = true;
                    }
                }
            }
            "rule" => self.push(vec![Piece::new("———", Look::Quiet)]),
            "table" => {
                for row in children(node) {
                    let cells: Vec<_> = children(row).iter().map(plain_text).collect();
                    self.push(vec![Piece::new(&cells.join(" | "), Look::Plain)]);
                }
            }
            _ if is_inline(node) => self.push_inline(std::slice::from_ref(node)),
            _ if children(node).is_empty() => self.push(vec![Piece::new(NOT_SHOWN, Look::Quiet)]),
            _ if children(node).iter().all(is_inline) => self.push_inline(children(node)),
            _ => self.read_blocks(children(node)),
        }
    }

    fn read_blocks(&mut self, nodes: &[Value]) {
        for node in nodes {
            self.read_block(node);
        }
    }

    fn read_list(&mut self, list: &Value, mut marker: impl FnMut(&Value) -> String) {
        for item in children(list) {
            let marker = marker(item);
            let width = marker.chars().count();
            self.next_marker.push_str(&marker);
            self.indent += width;
            self.read_block(item);
            self.indent -= width;
            self.next_marker.clear();
        }
    }

    fn read_beside_bar(&mut self, nodes: &[Value]) {
        self.bars += 1;
        self.read_blocks(nodes);
        self.bars -= 1;
    }

    fn push_inline(&mut self, nodes: &[Value]) {
        self.push_lines(inline_lines(nodes));
    }

    fn push_lines(&mut self, lines: Vec<Vec<Piece>>) {
        for pieces in lines {
            self.push(pieces);
        }
    }

    fn push(&mut self, pieces: Vec<Piece>) {
        let marker = std::mem::take(&mut self.next_marker);
        self.lines.push(DocumentLine {
            bars: self.bars,
            indent: self.indent.saturating_sub(marker.chars().count()),
            marker,
            pieces,
            keeps_spaces: false,
        });
    }
}

fn kind(node: &Value) -> &str {
    node["type"].as_str().unwrap_or_default()
}

fn children(node: &Value) -> &[Value] {
    node["content"].as_array().map_or(&[], Vec::as_slice)
}

fn text(node: &Value) -> Option<&str> {
    node["text"].as_str()
}

fn is_inline(node: &Value) -> bool {
    matches!(
        kind(node),
        "text"
            | "hardBreak"
            | "mention"
            | "emoji"
            | "date"
            | "status"
            | "inlineCard"
            | "blockCard"
            | "embedCard"
            | "media"
            | "mediaInline"
    )
}

fn inline_lines(nodes: &[Value]) -> Vec<Vec<Piece>> {
    let mut lines = vec![Vec::new()];
    for node in nodes {
        if kind(node) == "hardBreak" {
            lines.push(Vec::new());
        } else if let Some(line) = lines.last_mut() {
            line.extend(inline_pieces(node));
        }
    }
    lines
}

fn inline_pieces(node: &Value) -> Vec<Piece> {
    let attributes = &node["attrs"];
    let attribute = |name: &str| attributes[name].as_str().unwrap_or_default();
    match kind(node) {
        "text" => marked_text(node),
        "mention" => vec![Piece::new(attribute("text"), Look::Bold)],
        "emoji" => {
            let written = attributes["text"].as_str();
            let emoji = written.unwrap_or_else(|| attribute("shortName"));
            vec![Piece::new(emoji, Look::Plain)]
        }
        "date" => vec![Piece::new(&day(attribute("timestamp")), Look::Plain)],
        "status" => vec![Piece::new(&attribute("text").to_uppercase(), Look::Bold)],
        "inlineCard" | "blockCard" | "embedCard" => {
            vec![Piece::new(attribute("url"), Look::Link)]
        }
        "media" | "mediaInline" => {
            let name = match attribute("alt") {
                "" => "[picture or file]".into(),
                name => format!("[picture or file: {name}]"),
            };
            vec![Piece::new(&name, Look::Quiet)]
        }
        _ => vec![Piece::new(NOT_SHOWN, Look::Quiet)],
    }
}

fn marked_text(node: &Value) -> Vec<Piece> {
    let text = text(node).unwrap_or_default();
    let marks = node["marks"].as_array().map_or(&[][..], Vec::as_slice);
    let mark = |name: &str| marks.iter().find(|mark| kind(mark) == name);
    if let Some(link) = mark("link") {
        let address = link["attrs"]["href"].as_str().unwrap_or_default();
        let mut pieces = vec![Piece::new(text, Look::Link)];
        if address != text && !address.is_empty() {
            pieces.push(Piece::new(&format!(" ({address})"), Look::Quiet));
        }
        return pieces;
    }
    let look = if mark("strong").is_some() {
        Look::Bold
    } else {
        Look::Plain
    };
    vec![Piece::new(text, look)]
}

fn day(milliseconds: &str) -> String {
    let moment = milliseconds.parse().ok();
    let moment = moment.and_then(|moment| Timestamp::from_millisecond(moment).ok());
    moment.map_or_else(String::new, |moment| {
        moment.strftime("%-d %b %Y").to_string()
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn shown(content: &Value) -> Vec<String> {
        let document = json!({ "type": "doc", "version": 1, "content": content });
        let lines = read_document(&document);
        let written = |line: &DocumentLine| {
            let texts = line.pieces.iter().map(|piece| piece.text.as_str());
            let indent = " ".repeat(line.indent);
            let bars = "│ ".repeat(line.bars);
            format!("{bars}{indent}{}{}", line.marker, texts.collect::<String>())
        };
        lines.iter().map(written).collect()
    }

    fn paragraph(text: &str) -> Value {
        json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
    }

    fn list(kind: &str, items: &Value) -> Value {
        json!({ "type": kind, "content": items })
    }

    fn list_item(content: &Value) -> Value {
        json!({ "type": "listItem", "content": content })
    }

    fn looks(nodes: &Value) -> Vec<(String, Look)> {
        let document = json!({ "content": [{ "type": "paragraph", "content": nodes }] });
        let mut lines = read_document(&document);
        let pieces = lines.remove(0).pieces.into_iter();
        pieces
            .map(|piece| (piece.text.as_str().to_owned(), piece.look))
            .collect()
    }

    #[test]
    fn paragraphs_have_an_empty_line_between_them() {
        assert_eq!(
            shown(&json!([paragraph("a"), paragraph("b")])),
            ["a", "", "b"]
        );
        assert_eq!(read_document(&Value::Null), []);
    }

    #[test]
    fn lists_show_their_markers_and_levels() {
        let inner = list(
            "bulletList",
            &json!([list_item(&json!([paragraph("deep")]))]),
        );
        let bullets = list(
            "bulletList",
            &json!([
                list_item(&json!([paragraph("one"), paragraph("more"), inner])),
                list_item(&json!([paragraph("two")])),
            ]),
        );
        assert_eq!(
            shown(&json!([bullets])),
            ["• one", "  more", "  • deep", "• two"]
        );

        let mut numbers = list(
            "orderedList",
            &json!([
                list_item(&json!([paragraph("a")])),
                list_item(&json!([paragraph("b")]))
            ]),
        );
        assert_eq!(shown(&json!([numbers])), ["1. a", "2. b"]);
        numbers["attrs"] = json!({ "order": 9 });
        assert_eq!(shown(&json!([numbers])), ["9. a", "10. b"]);
    }

    #[test]
    fn tasks_and_decisions_show_their_state() {
        let task = |state: &str, text: &str| {
            json!({
                "type": "taskItem",
                "attrs": { "state": state },
                "content": [{ "type": "text", "text": text }]
            })
        };
        let inner = list("taskList", &json!([task("TODO", "c")]));
        let tasks = list(
            "taskList",
            &json!([task("DONE", "a"), task("TODO", "b"), inner]),
        );
        let decision =
            json!({ "type": "decisionItem", "content": [{ "type": "text", "text": "d" }] });
        let decisions = list("decisionList", &json!([decision]));

        let expected = ["[x] a", "[ ] b", "  [ ] c", "", "✓ d"];
        assert_eq!(shown(&json!([tasks, decisions])), expected);
    }

    #[test]
    fn blocks_keep_their_text() {
        let title = json!({ "title": "More" });
        let code = "if a {\n\tb  = c\n}";
        let inner = list(
            "bulletList",
            &json!([list_item(&json!([paragraph("deep")]))]),
        );
        let cell = |text: &str| json!({ "type": "tableCell", "content": [paragraph(text)] });
        for (node, expected) in [
            (
                list("blockquote", &json!([paragraph("a"), paragraph("b")])),
                &["│ a", "│ b"][..],
            ),
            (
                list(
                    "panel",
                    &json!([list(
                        "bulletList",
                        &json!([list_item(&json!([paragraph("a"), inner]))])
                    )]),
                ),
                &["│ • a", "│   • deep"],
            ),
            (
                json!({ "type": "expand", "attrs": title, "content": [paragraph("a")] }),
                &["More", "│ a"],
            ),
            (
                json!({ "type": "codeBlock", "content": [{ "type": "text", "text": code }] }),
                &["if a {", "    b  = c", "}"],
            ),
            (json!({ "type": "rule" }), &["———"]),
            (
                list(
                    "table",
                    &json!([{ "type": "tableRow", "content": [cell("a"), cell("b")] }]),
                ),
                &["a | b"],
            ),
            (
                json!({ "type": "mediaSingle", "content": [{ "type": "media", "attrs": {} }] }),
                &["[picture or file]"],
            ),
            (
                json!({ "type": "blockCard", "attrs": { "url": "https://acme.test" } }),
                &["https://acme.test"],
            ),
            (list("layoutSection", &json!([paragraph("a")])), &["a"]),
            (json!({ "type": "extension" }), &[NOT_SHOWN]),
        ] {
            assert_eq!(shown(&json!([node])), expected, "{node}");
        }
    }

    #[test]
    fn what_follows_a_panel_has_no_bar() {
        let panel = list("panel", &json!([paragraph("a")]));

        assert_eq!(shown(&json!([panel, paragraph("b")])), ["│ a", "", "b"]);
    }

    #[test]
    fn an_empty_list_item_shows_nothing() {
        let items = json!([list_item(&json!([])), list_item(&json!([paragraph("a")]))]);

        assert_eq!(shown(&json!([list("bulletList", &items)])), ["• a"]);
    }

    #[test]
    fn a_caption_stays_on_one_line() {
        let caption = json!({ "type": "caption", "content": [
            { "type": "text", "text": "see " },
            { "type": "text", "text": "this", "marks": [{ "type": "strong" }] }
        ]});
        let picture = json!({ "type": "media", "attrs": {} });
        let node = list("mediaSingle", &json!([picture, caption]));

        assert_eq!(shown(&json!([node])), ["[picture or file]", "see this"]);
    }

    #[test]
    fn text_keeps_its_look() {
        let link = |to: &str| json!([{ "type": "link", "attrs": { "href": to } }]);
        let nodes = json!([
            { "type": "text", "text": "plain" },
            { "type": "text", "text": "bold", "marks": [{ "type": "strong" }] },
            { "type": "text", "text": "italic", "marks": [{ "type": "em" }] },
            { "type": "text", "text": "site", "marks": link("https://acme.test") },
            { "type": "text", "text": "https://acme.test", "marks": link("https://acme.test") },
            { "type": "mention", "attrs": { "text": "@Mira" } },
            { "type": "emoji", "attrs": { "shortName": ":smile:", "text": "😄" } },
            { "type": "emoji", "attrs": { "shortName": ":own:" } },
            { "type": "date", "attrs": { "timestamp": "1798675200000" } },
            { "type": "date", "attrs": { "timestamp": "soon" } },
            { "type": "status", "attrs": { "text": "ready" } },
            { "type": "inlineCard", "attrs": { "url": "https://acme.test/1" } },
            { "type": "mediaInline", "attrs": { "alt": "plan.png" } },
            { "type": "somethingNew" }
        ]);
        let expected = [
            ("plain", Look::Plain),
            ("bold", Look::Bold),
            ("italic", Look::Plain),
            ("site", Look::Link),
            (" (https://acme.test)", Look::Quiet),
            ("https://acme.test", Look::Link),
            ("@Mira", Look::Bold),
            ("😄", Look::Plain),
            (":own:", Look::Plain),
            ("31 Dec 2026", Look::Plain),
            ("", Look::Plain),
            ("READY", Look::Bold),
            ("https://acme.test/1", Look::Link),
            ("[picture or file: plan.png]", Look::Quiet),
            (NOT_SHOWN, Look::Quiet),
        ];
        assert_eq!(
            looks(&nodes),
            expected.map(|(text, look)| (text.to_owned(), look))
        );
    }

    #[test]
    fn a_heading_is_bold_and_a_break_starts_a_line() {
        let nodes = json!([
            { "type": "text", "text": "a" },
            { "type": "hardBreak" },
            { "type": "text", "text": "b" }
        ]);
        let document = json!({ "content": [{ "type": "heading", "content": nodes }] });

        let lines = read_document(&document);

        let pieces: Vec<_> = lines.into_iter().map(|line| line.pieces).collect();
        let bold = |text| vec![Piece::new(text, Look::Bold)];
        assert_eq!(pieces, [bold("a"), bold("b")]);
    }
}
