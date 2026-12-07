//! Markdown reduced to blocks of styled spans, so the UI draws without knowing about Markdown.
//! Raw HTML is shown as text, never interpreted, and images are never fetched: `![alt](url)` reads as
//! a link with its alt text.

use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub strike: bool,
    pub link: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
    /// Link target, for spans with `style.link`.
    pub href: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Span>),
    Heading {
        level: u8,
        spans: Vec<Span>,
    },
    Code {
        lang: Option<String>,
        text: String,
    },
    Quote(Vec<Block>),
    /// `start` is Some for an ordered list.
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Rule,
    Table {
        aligns: Vec<Align>,
        head: Vec<Vec<Span>>,
        rows: Vec<Vec<Vec<Span>>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Default)]
struct TableState {
    aligns: Vec<Align>,
    head: Vec<Vec<Span>>,
    rows: Vec<Vec<Vec<Span>>>,
    row: Vec<Vec<Span>>,
}

struct Builder {
    /// Open containers: each collects finished blocks.
    stack: Vec<Vec<Block>>,
    spans: Vec<Span>,
    style: Style,
    href: Option<String>,
    code: Option<(Option<String>, String)>,
    lists: Vec<(Option<u64>, Vec<Vec<Block>>)>,
    table: Option<TableState>,
}

impl Builder {
    fn push_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some((_, buf)) = &mut self.code {
            buf.push_str(text);
            return;
        }
        if let Some(last) = self.spans.last_mut() {
            if last.style == self.style && last.href == self.href {
                last.text.push_str(text);
                return;
            }
        }
        self.spans.push(Span {
            text: text.to_owned(),
            style: self.style,
            href: self.href.clone(),
        });
    }

    fn flush_inline(&mut self) -> Vec<Span> {
        std::mem::take(&mut self.spans)
    }

    fn block(&mut self, b: Block) {
        if let Some(top) = self.stack.last_mut() {
            top.push(b);
        }
    }

    /// Text directly inside a tight list item has no paragraph; close it as one.
    fn close_loose_text(&mut self) {
        if !self.spans.is_empty() {
            let spans = self.flush_inline();
            self.block(Block::Paragraph(spans));
        }
    }
}

/// Markdown as a model writes it: a single newline joins the lines of a paragraph.
pub fn parse(src: &str) -> Vec<Block> {
    parse_with(src, false)
}

/// Markdown as a person types it into the message box: every newline they typed stays a line break.
pub fn parse_typed(src: &str) -> Vec<Block> {
    parse_with(src, true)
}

fn parse_with(src: &str, typed: bool) -> Vec<Block> {
    let mut b = Builder {
        stack: vec![Vec::new()],
        spans: Vec::new(),
        style: Style::default(),
        href: None,
        code: None,
        lists: Vec::new(),
        table: None,
    };
    let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS;
    for ev in Parser::new_ext(src, opts) {
        match ev {
            Event::Start(tag) => match tag {
                Tag::Emphasis => b.style.italic = true,
                Tag::Strong => b.style.bold = true,
                Tag::Strikethrough => b.style.strike = true,
                Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                    b.style.link = true;
                    b.href = Some(dest_url.to_string());
                }
                Tag::Table(aligns) => {
                    b.close_loose_text();
                    b.table = Some(TableState {
                        aligns: aligns
                            .iter()
                            .map(|a| match a {
                                Alignment::Center => Align::Center,
                                Alignment::Right => Align::Right,
                                _ => Align::Left,
                            })
                            .collect(),
                        ..TableState::default()
                    });
                }
                Tag::CodeBlock(kind) => {
                    b.close_loose_text();
                    let lang = match kind {
                        CodeBlockKind::Fenced(l) if !l.is_empty() => Some(l.to_string()),
                        _ => None,
                    };
                    b.code = Some((lang, String::new()));
                }
                Tag::BlockQuote(_) => {
                    b.close_loose_text();
                    b.stack.push(Vec::new());
                }
                Tag::List(start) => {
                    b.close_loose_text();
                    b.lists.push((start, Vec::new()));
                }
                Tag::Item => b.stack.push(Vec::new()),
                _ => {}
            },
            Event::End(end) => match end {
                TagEnd::Emphasis => b.style.italic = false,
                TagEnd::Strong => b.style.bold = false,
                TagEnd::Strikethrough => b.style.strike = false,
                TagEnd::Link | TagEnd::Image => {
                    b.style.link = false;
                    b.href = None;
                }
                TagEnd::TableCell => {
                    let spans = b.flush_inline();
                    if let Some(t) = &mut b.table {
                        t.row.push(spans);
                    }
                }
                TagEnd::TableHead => {
                    if let Some(t) = &mut b.table {
                        t.head = std::mem::take(&mut t.row);
                    }
                }
                TagEnd::TableRow => {
                    if let Some(t) = &mut b.table {
                        let row = std::mem::take(&mut t.row);
                        t.rows.push(row);
                    }
                }
                TagEnd::Table => {
                    if let Some(t) = b.table.take() {
                        b.block(Block::Table {
                            aligns: t.aligns,
                            head: t.head,
                            rows: t.rows,
                        });
                    }
                }
                TagEnd::Paragraph => {
                    let spans = b.flush_inline();
                    b.block(Block::Paragraph(spans));
                }
                TagEnd::Heading(level) => {
                    let spans = b.flush_inline();
                    let level = match level {
                        HeadingLevel::H1 => 1,
                        HeadingLevel::H2 => 2,
                        HeadingLevel::H3 => 3,
                        HeadingLevel::H4 => 4,
                        HeadingLevel::H5 => 5,
                        HeadingLevel::H6 => 6,
                    };
                    b.block(Block::Heading { level, spans });
                }
                TagEnd::CodeBlock => {
                    if let Some((lang, text)) = b.code.take() {
                        b.block(Block::Code {
                            lang,
                            text: text.trim_end_matches('\n').to_owned(),
                        });
                    }
                }
                TagEnd::BlockQuote(_) => {
                    b.close_loose_text();
                    let inner = b.stack.pop().unwrap_or_default();
                    b.block(Block::Quote(inner));
                }
                TagEnd::Item => {
                    b.close_loose_text();
                    let item = b.stack.pop().unwrap_or_default();
                    if let Some((_, items)) = b.lists.last_mut() {
                        items.push(item);
                    }
                }
                TagEnd::List(_) => {
                    if let Some((start, items)) = b.lists.pop() {
                        b.block(Block::List { start, items });
                    }
                }
                _ => {}
            },
            Event::Text(t) => b.push_text(&t),
            Event::Code(t) => {
                let saved = b.style;
                b.style.code = true;
                b.push_text(&t);
                b.style = saved;
            }
            Event::Html(t) | Event::InlineHtml(t) => b.push_text(&t),
            Event::SoftBreak => b.push_text(if typed { "\n" } else { " " }),
            Event::TaskListMarker(done) => b.push_text(if done { "☑ " } else { "☐ " }),
            Event::HardBreak => b.push_text("\n"),
            Event::Rule => b.block(Block::Rule),
            _ => {}
        }
    }
    b.close_loose_text();
    b.stack.pop().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(spans: &[Span]) -> String {
        spans.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn paragraphs_carry_inline_styles() {
        let b = parse("Hello **bold** and `code` and *it*.");
        let Block::Paragraph(s) = &b[0] else { panic!() };
        assert_eq!(plain(s), "Hello bold and code and it.");
        assert!(s.iter().any(|x| x.text == "bold" && x.style.bold));
        assert!(s.iter().any(|x| x.text == "code" && x.style.code));
        assert!(s.iter().any(|x| x.text == "it" && x.style.italic));
    }

    #[test]
    fn fenced_code_keeps_language_and_text_verbatim() {
        let b = parse("```rust\nfn main() {\n    **not bold**\n}\n```");
        assert_eq!(
            b,
            [Block::Code {
                lang: Some("rust".into()),
                text: "fn main() {\n    **not bold**\n}".into()
            }]
        );
    }

    #[test]
    fn lists_quotes_and_headings_nest() {
        let b = parse("# T\n\n1. one\n2. two\n\n> quoted\n\n- a\n- b");
        assert!(matches!(&b[0], Block::Heading { level: 1, .. }));
        let Block::List {
            start: Some(1),
            items,
        } = &b[1]
        else {
            panic!("{b:?}")
        };
        assert_eq!(items.len(), 2);
        assert!(matches!(&b[2], Block::Quote(q) if matches!(&q[0], Block::Paragraph(_))));
        let Block::List { start: None, items } = &b[3] else {
            panic!()
        };
        assert!(matches!(&items[0][0], Block::Paragraph(s) if plain(s) == "a"));
    }

    #[test]
    fn links_keep_their_target() {
        let b = parse("[docs](https://example.com)");
        let Block::Paragraph(s) = &b[0] else { panic!() };
        assert_eq!(s[0].href.as_deref(), Some("https://example.com"));
        assert!(s[0].style.link);
    }

    #[test]
    fn raw_html_is_text_not_markup() {
        let b = parse("<script>alert(1)</script>");
        let text: String = b
            .iter()
            .filter_map(|x| {
                if let Block::Paragraph(s) = x {
                    Some(plain(s))
                } else {
                    None
                }
            })
            .collect();
        assert!(text.contains("<script>"));
    }

    #[test]
    fn tables_keep_head_rows_and_alignment() {
        let b = parse("| Name | **Size** |\n|:--|--:|\n| a.rs | 10 |\n| b.rs | `20` |");
        let Block::Table { aligns, head, rows } = &b[0] else {
            panic!("{b:?}")
        };
        assert_eq!(aligns, &[Align::Left, Align::Right]);
        assert_eq!(
            head.iter().map(|c| plain(c)).collect::<Vec<_>>(),
            ["Name", "Size"]
        );
        assert!(head[1][0].style.bold);
        assert_eq!(rows.len(), 2);
        assert_eq!(plain(&rows[1][1]), "20");
        assert!(rows[1][1][0].style.code);
    }

    #[test]
    fn task_items_show_their_box() {
        let b = parse("- [x] done\n- [ ] todo");
        let Block::List { items, .. } = &b[0] else {
            panic!()
        };
        assert!(matches!(&items[0][0], Block::Paragraph(s) if plain(s) == "☑ done"));
        assert!(matches!(&items[1][0], Block::Paragraph(s) if plain(s) == "☐ todo"));
    }

    #[test]
    fn images_are_links_never_fetched() {
        let b = parse("![a chart](https://example.com/c.png)");
        let Block::Paragraph(s) = &b[0] else { panic!() };
        assert_eq!(plain(s), "a chart");
        assert!(s[0].style.link);
        assert_eq!(s[0].href.as_deref(), Some("https://example.com/c.png"));
    }

    #[test]
    fn typed_newlines_stay_line_breaks() {
        let Block::Paragraph(s) = &parse_typed("first\nsecond")[0] else {
            panic!()
        };
        assert_eq!(plain(s), "first\nsecond");
        let Block::Paragraph(s) = &parse("first\nsecond")[0] else {
            panic!()
        };
        assert_eq!(plain(s), "first second");
    }

    #[test]
    fn half_streamed_markdown_does_not_panic() {
        for src in [
            "```rust\nfn",
            "**bol",
            "- a\n  - ",
            "> ",
            "[x](",
            "`co",
            "| a |\n|--",
            "| a | b |\n|---|---|\n| 1",
        ] {
            let _ = parse(src);
        }
    }
}
