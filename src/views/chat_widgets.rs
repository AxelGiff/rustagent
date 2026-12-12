//! Selectable chat markdown rendering (with command/code copy buttons) and
//! auto-growing multiline prompt input for the chat panel.

use crate::views::ui;
use bytes::Bytes;
use freya::clipboard::Clipboard;
use freya::prelude::*;
use freya::text_edit::{EditableConfig, EditableEvent, EditorLine, TextEditor, use_editable};
use std::borrow::Cow;

/// Computes the vertical height for the chat input box based on newlines and wrapping.
pub fn compute_chat_input_height(text: &str) -> f32 {
    let lines: usize = text
        .split('\n')
        .map(|l| (l.chars().count() / 48) + 1)
        .sum::<usize>()
        .max(1);
    (lines as f32 * 20.0 + 20.0).clamp(40.0, 180.0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum InlineSeg {
    Plain(String),
    Bold(String),
    Italic(String),
    Code(String),
}

/// Splits a markdown line into inline segments (`**bold**`, `*italic*`, `` `code` ``).
fn parse_inline_segments(line: &str) -> Vec<InlineSeg> {
    let mut out = Vec::new();
    let mut plain = String::new();
    let mut rest = line;

    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**")
            && end > 0
        {
            if !plain.is_empty() {
                out.push(InlineSeg::Plain(std::mem::take(&mut plain)));
            }
            out.push(InlineSeg::Bold(after[..end].to_string()));
            rest = &after[end + 2..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
            && end > 0
        {
            if !plain.is_empty() {
                out.push(InlineSeg::Plain(std::mem::take(&mut plain)));
            }
            out.push(InlineSeg::Code(after[..end].to_string()));
            rest = &after[end + 1..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('*')
            && !after.starts_with('*')
            && let Some(end) = after.find('*')
            && end > 0
        {
            if !plain.is_empty() {
                out.push(InlineSeg::Plain(std::mem::take(&mut plain)));
            }
            out.push(InlineSeg::Italic(after[..end].to_string()));
            rest = &after[end + 1..];
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        plain.push(ch);
        rest = &rest[ch.len_utf8()..];
    }

    if !plain.is_empty() {
        out.push(InlineSeg::Plain(plain));
    }
    out
}

fn selectable_with_cursor() -> SelectableText {
    SelectableText::new()
        .on_pointer_enter(|_| Cursor::set(CursorIcon::Text))
        .on_pointer_leave(|_| Cursor::set(CursorIcon::default()))
}

fn build_selectable_inline(
    line: &str,
    font_size: f32,
    base_weight: FontWeight,
    text_color: Color,
    c: &ColorsSheet,
) -> SelectableText {
    let mut st = selectable_with_cursor().width(Size::fill());
    let segments = parse_inline_segments(line);
    if segments.is_empty() {
        return st.span(
            Span::new(" ")
                .font_size(font_size)
                .font_weight(base_weight)
                .color(text_color),
        );
    }
    for seg in segments {
        let span = match seg {
            InlineSeg::Plain(t) => Span::new(t)
                .font_size(font_size)
                .font_weight(base_weight)
                .color(text_color),
            InlineSeg::Bold(t) => Span::new(t)
                .font_size(font_size)
                .font_weight(FontWeight::BOLD)
                .color(text_color),
            InlineSeg::Italic(t) => Span::new(t)
                .font_size(font_size)
                .font_weight(base_weight)
                .font_slant(FontSlant::Italic)
                .color(text_color),
            InlineSeg::Code(t) => Span::new(t)
                .font_size((font_size - 1.0).max(11.0))
                .font_family("JetBrains Mono")
                .color(c.primary),
        };
        st = st.span(span);
    }
    st
}

const COPY_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>"#;

const CHECK_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>"#;

fn copy_button(
    block_key: String,
    payload: String,
    c: &ColorsSheet,
    mut copied_id: State<Option<String>>,
) -> Element {
    let is_copied = copied_id.read().as_deref() == Some(block_key.as_str());
    let icon_color = if is_copied {
        Color::from_rgb(34, 197, 94)
    } else {
        c.text_secondary
    };
    let key_for_click = block_key;
    let payload_for_click = payload;
    ui::clickable(
        rect()
            .width(Size::px(26.))
            .height(Size::px(24.))
            .center()
            .background(if is_copied {
                c.surface_tertiary
            } else {
                Color::TRANSPARENT
            })
            .corner_radius(4.)
            .on_press(move |_| {
                let _ = Clipboard::set(payload_for_click.clone());
                *copied_id.write() = Some(key_for_click.clone());
            })
            .child(
                SvgViewer::new(Bytes::from_static(if is_copied {
                    CHECK_SVG
                } else {
                    COPY_SVG
                }))
                .width(Size::px(13.))
                .height(Size::px(13.))
                .show_loader(false)
                .color(icon_color),
            ),
    )
    .into_element()
}

fn render_code_card(
    block_key: String,
    lang: &str,
    code: &str,
    c: &ColorsSheet,
    copied_id: State<Option<String>>,
) -> Element {
    let tag_label = if lang.trim().is_empty() {
        "commande / code".to_string()
    } else {
        lang.trim().to_string()
    };
    let trimmed_code = code.trim_matches('\n').to_string();
    let copy_payload = trimmed_code.trim().to_string();

    rect()
        .width(Size::fill())
        .background(c.surface_primary)
        .corner_radius(6.)
        .border(Border::new().fill(c.border).width(1.))
        .content(Content::Flex)
        .child(
            rect()
                .width(Size::fill())
                .horizontal()
                .cross_align(Alignment::Center)
                .content(Content::Flex)
                .padding(Gaps::new(4., 8., 4., 10.))
                .background(c.surface_secondary)
                .border(Border::new().fill(c.border).width(BorderWidth {
                    top: 0.,
                    right: 0.,
                    bottom: 1.,
                    left: 0.,
                }))
                .child(ui::mono(tag_label, 10.5, c.text_placeholder))
                .child(ui::spacer())
                .child(copy_button(block_key, copy_payload, c, copied_id)),
        )
        .child(
            rect()
                .width(Size::fill())
                .padding(Gaps::new(8., 10., 8., 10.))
                .child(
                    selectable_with_cursor().width(Size::fill()).span(
                        Span::new(trimmed_code)
                            .font_family("JetBrains Mono")
                            .font_size(12.)
                            .color(c.text_primary),
                    ),
                ),
        )
        .into_element()
}

fn render_command_strip(
    block_key: String,
    raw_line: &str,
    c: &ColorsSheet,
    copied_id: State<Option<String>>,
) -> Element {
    let cmd = raw_line
        .trim()
        .strip_prefix("$ ")
        .unwrap_or(raw_line)
        .trim();
    rect()
        .width(Size::fill())
        .horizontal()
        .cross_align(Alignment::Center)
        .content(Content::Flex)
        .spacing(8.)
        .padding(Gaps::new(5., 8., 5., 10.))
        .background(c.surface_primary)
        .corner_radius(6.)
        .border(Border::new().fill(c.border).width(1.))
        .child(
            rect().width(Size::flex(1.)).child(
                selectable_with_cursor().width(Size::fill()).span(
                    Span::new(format!("$ {}", cmd))
                        .font_family("JetBrains Mono")
                        .font_size(12.)
                        .color(c.text_primary),
                ),
            ),
        )
        .child(copy_button(block_key, cmd.to_string(), c, copied_id))
        .into_element()
}

fn is_table_row(trimmed: &str) -> bool {
    trimmed.starts_with('|') && trimmed.ends_with('|') && trimmed.len() >= 2
}

fn is_table_separator(trimmed: &str) -> bool {
    is_table_row(trimmed)
        && trimmed.trim_matches('|').split('|').all(|cell| {
            let s = cell.trim();
            !s.is_empty() && s.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
        })
}

fn split_table_cells(trimmed: &str) -> Vec<String> {
    trimmed
        .trim_matches('|')
        .split('|')
        .map(|s| s.trim().to_string())
        .collect()
}

fn render_table(rows: &[Vec<String>], text_color: Color, c: &ColorsSheet) -> Element {
    let Some(header_cells) = rows.first() else {
        return ui::empty();
    };
    let mut head = TableHead::new();
    let mut header_row = TableRow::new();
    for (col_idx, cell) in header_cells.iter().enumerate() {
        header_row = header_row.child(TableCell::new().key(col_idx).child(
            build_selectable_inline(cell, 12.5, FontWeight::BOLD, text_color, c),
        ));
    }
    head = head.child(header_row);

    let mut body = TableBody::new();
    for (row_idx, row) in rows.iter().skip(1).enumerate() {
        let mut table_row = TableRow::new().key(row_idx);
        for (col_idx, cell) in row.iter().enumerate() {
            table_row = table_row.child(TableCell::new().key(col_idx).child(
                build_selectable_inline(cell, 12.5, FontWeight::NORMAL, text_color, c),
            ));
        }
        body = body.child(table_row);
    }

    Table::new().child(head).child(body).into_element()
}

#[derive(Clone, Debug, PartialEq)]
enum TextLine {
    Heading { size: f32, text: String },
    Bullet(String),
    Plain(String),
    Blank,
}

#[derive(Clone, Debug, PartialEq)]
enum MdBlock {
    TextSection(Vec<TextLine>),
    CodeBlock { lang: String, code: String },
    CommandLine(String),
    Table(Vec<Vec<String>>),
    Blockquote(String),
    Divider,
}

fn parse_heading(trimmed: &str) -> Option<(f32, &str)> {
    trimmed
        .strip_prefix("###### ")
        .map(|h| (13.0, h))
        .or_else(|| trimmed.strip_prefix("##### ").map(|h| (13.5, h)))
        .or_else(|| trimmed.strip_prefix("#### ").map(|h| (14.0, h)))
        .or_else(|| trimmed.strip_prefix("### ").map(|h| (15.0, h)))
        .or_else(|| trimmed.strip_prefix("## ").map(|h| (17.0, h)))
        .or_else(|| trimmed.strip_prefix("# ").map(|h| (20.0, h)))
}

fn is_divider(trimmed: &str) -> bool {
    trimmed == "---" || trimmed == "***" || trimmed == "___"
}

fn flush_text_section(blocks: &mut Vec<MdBlock>, buf: &mut Vec<TextLine>) {
    while buf.last() == Some(&TextLine::Blank) {
        buf.pop();
    }
    while buf.first() == Some(&TextLine::Blank) {
        buf.remove(0);
    }
    if !buf.is_empty() {
        blocks.push(MdBlock::TextSection(std::mem::take(buf)));
    }
}

/// Parses Markdown text into top-level visual blocks, grouping consecutive prose,
/// headings, and bullets into single `TextSection` blocks and guaranteeing forward progress.
fn parse_markdown_blocks(text: &str) -> Vec<MdBlock> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut text_buf: Vec<TextLine> = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            if !text_buf.is_empty() && text_buf.last() != Some(&TextLine::Blank) {
                text_buf.push(TextLine::Blank);
            }
            i += 1;
            continue;
        }

        if let Some(lang) = trimmed.strip_prefix("```") {
            flush_text_section(&mut blocks, &mut text_buf);
            let mut code_lines = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            blocks.push(MdBlock::CodeBlock {
                lang: lang.trim().to_string(),
                code: code_lines.join("\n"),
            });
            continue;
        }

        if trimmed.starts_with("$ ") && trimmed.len() > 2 {
            flush_text_section(&mut blocks, &mut text_buf);
            blocks.push(MdBlock::CommandLine(trimmed.to_string()));
            i += 1;
            continue;
        }

        if is_table_row(trimmed) && i + 1 < lines.len() && is_table_separator(lines[i + 1].trim()) {
            flush_text_section(&mut blocks, &mut text_buf);
            let mut table_rows = vec![split_table_cells(trimmed)];
            i += 2;
            while i < lines.len() && is_table_row(lines[i].trim()) {
                table_rows.push(split_table_cells(lines[i].trim()));
                i += 1;
            }
            blocks.push(MdBlock::Table(table_rows));
            continue;
        }

        if is_divider(trimmed) {
            flush_text_section(&mut blocks, &mut text_buf);
            blocks.push(MdBlock::Divider);
            i += 1;
            continue;
        }

        if trimmed.starts_with("> ") || trimmed == ">" {
            flush_text_section(&mut blocks, &mut text_buf);
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let q = lines[i].trim();
                if let Some(rest) = q.strip_prefix("> ") {
                    quote_lines.push(rest);
                } else if q == ">" {
                    quote_lines.push("");
                } else {
                    break;
                }
                i += 1;
            }
            blocks.push(MdBlock::Blockquote(quote_lines.join("\n")));
            continue;
        }

        if let Some((size, title)) = parse_heading(trimmed) {
            text_buf.push(TextLine::Heading {
                size,
                text: title.to_string(),
            });
            i += 1;
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            text_buf.push(TextLine::Bullet(rest.to_string()));
            i += 1;
            continue;
        }

        text_buf.push(TextLine::Plain(line.to_string()));
        i += 1;
    }

    flush_text_section(&mut blocks, &mut text_buf);
    blocks
}

fn push_inline_spans(
    mut st: SelectableText,
    text: &str,
    font_size: f32,
    base_weight: FontWeight,
    text_color: Color,
    c: &ColorsSheet,
) -> SelectableText {
    let segments = parse_inline_segments(text);
    if segments.is_empty() {
        return st.span(
            Span::new(" ")
                .font_size(font_size)
                .font_weight(base_weight)
                .color(text_color),
        );
    }
    for seg in segments {
        let span = match seg {
            InlineSeg::Plain(t) => Span::new(t)
                .font_size(font_size)
                .font_weight(base_weight)
                .color(text_color),
            InlineSeg::Bold(t) => Span::new(t)
                .font_size(font_size)
                .font_weight(FontWeight::BOLD)
                .color(text_color),
            InlineSeg::Italic(t) => Span::new(t)
                .font_size(font_size)
                .font_weight(base_weight)
                .font_slant(FontSlant::Italic)
                .color(text_color),
            InlineSeg::Code(t) => Span::new(t)
                .font_size((font_size - 1.0).max(11.0))
                .font_family("JetBrains Mono")
                .color(c.primary),
        };
        st = st.span(span);
    }
    st
}

fn render_text_section(lines: &[TextLine], text_color: Color, c: &ColorsSheet) -> Element {
    let mut st = selectable_with_cursor().width(Size::fill());
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            st = st.span(Span::new("\n").font_size(13.5).color(text_color));
        }
        match line {
            TextLine::Blank => {
                st = st.span(Span::new("").font_size(6.0).color(text_color));
            }
            TextLine::Heading { size, text } => {
                st = push_inline_spans(st, text, *size, FontWeight::BOLD, text_color, c);
            }
            TextLine::Bullet(rest) => {
                st = st.span(Span::new("• ").font_size(13.5).color(text_color));
                st = push_inline_spans(st, rest, 13.5, FontWeight::NORMAL, text_color, c);
            }
            TextLine::Plain(raw) => {
                st = push_inline_spans(st, raw, 13.5, FontWeight::NORMAL, text_color, c);
            }
        }
    }
    st.into_element()
}

/// Renders Markdown conversation text with batched mouse text selection (`SelectableText`)
/// and compact icon copy buttons on code blocks and `$ <command>` lines.
pub fn render_selectable_markdown(
    msg_idx: usize,
    text: &str,
    text_color: Color,
    c: &ColorsSheet,
    copied_id: State<Option<String>>,
) -> Element {
    let blocks = parse_markdown_blocks(text);
    if blocks.is_empty() {
        return ui::empty();
    }

    let mut elements: Vec<Element> = Vec::with_capacity(blocks.len());
    let mut block_counter = 0usize;

    for block in blocks {
        match block {
            MdBlock::TextSection(lines) => {
                elements.push(render_text_section(&lines, text_color, c));
            }
            MdBlock::CodeBlock { lang, code } => {
                let key = format!("m{}_b{}", msg_idx, block_counter);
                block_counter += 1;
                elements.push(render_code_card(key, &lang, &code, c, copied_id));
            }
            MdBlock::CommandLine(raw) => {
                let key = format!("m{}_b{}", msg_idx, block_counter);
                block_counter += 1;
                elements.push(render_command_strip(key, &raw, c, copied_id));
            }
            MdBlock::Table(rows) => {
                elements.push(render_table(&rows, text_color, c));
            }
            MdBlock::Divider => {
                elements.push(
                    rect()
                        .width(Size::fill())
                        .height(Size::px(1.))
                        .background(c.border)
                        .into_element(),
                );
            }
            MdBlock::Blockquote(joined) => {
                elements.push(
                    rect()
                        .width(Size::fill())
                        .padding(Gaps::new(6., 10., 6., 12.))
                        .background(c.surface_tertiary)
                        .border(Border::new().fill(c.border).width(BorderWidth {
                            top: 0.,
                            right: 0.,
                            bottom: 0.,
                            left: 3.,
                        }))
                        .child(
                            selectable_with_cursor().width(Size::fill()).span(
                                Span::new(joined)
                                    .font_size(13.)
                                    .font_slant(FontSlant::Italic)
                                    .color(text_color),
                            ),
                        )
                        .into_element(),
                );
            }
        }
    }

    ui::col(8.)
        .width(Size::fill())
        .children(elements)
        .into_element()
}

/// Renders a user prompt bubble with mouse text selection and copy buttons when
/// the prompt contains fenced code/command blocks or `$ <command>` lines.
pub fn render_user_message_content(
    msg_idx: usize,
    text: &str,
    text_color: Color,
    c: &ColorsSheet,
    copied_id: State<Option<String>>,
) -> Element {
    let has_commands = text.contains("```")
        || text.lines().any(|l| {
            let t = l.trim();
            t.starts_with("$ ") && t.len() > 2
        });
    if has_commands {
        render_selectable_markdown(msg_idx, text, text_color, c, copied_id)
    } else {
        selectable_with_cursor()
            .span(
                Span::new(text.to_string())
                    .font_size(13.5)
                    .color(text_color),
            )
            .into_element()
    }
}

/// Auto-growing multiline chat prompt input (`Enter` submits, `Shift+Enter` inserts newline).
#[derive(Clone, PartialEq)]
pub struct AutoGrowChatInput {
    value: Writable<String>,
    placeholder: Cow<'static, str>,
    on_submit: EventHandler<String>,
    colors: ColorsSheet,
    key: DiffKey,
}

impl KeyExt for AutoGrowChatInput {
    fn write_key(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl AutoGrowChatInput {
    pub fn new(
        value: impl Into<Writable<String>>,
        placeholder: impl Into<Cow<'static, str>>,
        on_submit: impl Into<EventHandler<String>>,
        colors: ColorsSheet,
    ) -> Self {
        Self {
            value: value.into(),
            placeholder: placeholder.into(),
            on_submit: on_submit.into(),
            colors,
            key: DiffKey::default(),
        }
    }
}

impl Component for AutoGrowChatInput {
    fn render(&self) -> impl IntoElement {
        let a11y_id = use_hook(AccessibilityId::new_unique);
        let focus = use_focus(a11y_id);
        let holder = use_state(ParagraphHolder::default);
        let mut area = use_state(Area::default);
        let mut hovering = use_state(|| false);
        let mut is_dragging = use_state(|| false);
        let mut editable = use_editable(|| self.value.read().to_string(), EditableConfig::new);
        let mut value = self.value.clone();

        if *value.read() != editable.editor().read().committed_text() {
            let mut editor = editable.editor_mut().write();
            editor.clear_preedit();
            editor.set(&value.read());
            editor.editor_history_mut().clear();
            editor.clear_selection();
        }

        let display_placeholder =
            value.read().is_empty() && !editable.editor().read().has_preedit();
        let on_submit = self.on_submit.clone();

        let on_ime_preedit = move |e: Event<ImePreeditEventData>| {
            let mut editor = editable.editor_mut().write();
            if e.data().text.is_empty() {
                editor.clear_preedit();
            } else {
                editor.set_preedit(&e.data().text);
            }
        };

        let on_key_down = move |e: Event<KeyboardEventData>| {
            let key = e.key.clone();
            let modifiers = e.modifiers;

            match &key {
                Key::Named(NamedKey::Tab) => {}
                Key::Named(NamedKey::Enter) if !modifiers.contains(Modifiers::SHIFT) => {
                    e.stop_propagation();
                    e.prevent_default();
                    let text = editable.editor().peek().committed_text();
                    on_submit.call(text);
                }
                Key::Named(NamedKey::Enter) => {
                    e.stop_propagation();
                    e.prevent_default();
                    editable.process_event(EditableEvent::KeyDown {
                        key: &Key::Named(NamedKey::Enter),
                        modifiers: Modifiers::empty(),
                    });
                    *value.write() = editable.editor().read().committed_text();
                }
                Key::Named(NamedKey::Escape) => {
                    e.stop_propagation();
                    e.prevent_default();
                    a11y_id.request_unfocus();
                    Cursor::set(CursorIcon::default());
                }
                _ => {
                    e.stop_propagation();
                    e.prevent_default();
                    editable.process_event(EditableEvent::KeyDown {
                        key: &key,
                        modifiers,
                    });
                    *value.write() = editable.editor().read().committed_text();
                }
            }
        };

        let on_key_up = move |e: Event<KeyboardEventData>| {
            e.stop_propagation();
            editable.process_event(EditableEvent::KeyUp { key: &e.key });
        };

        let on_input_focus_press = move |e: Event<FocusPressEventData>| {
            e.stop_propagation();
            e.prevent_default();
            is_dragging.set_if_modified(true);
            if !display_placeholder {
                let area = area.read().to_f64();
                let global_location = e.global_location().clamp(area.min(), area.max());
                let location = (global_location - area.min()).to_point();
                editable.process_event(EditableEvent::Down {
                    location,
                    editor_line: EditorLine::SingleParagraph,
                    holder: &holder.read(),
                });
            }
            a11y_id.request_focus();
        };

        let on_focus_press = move |e: Event<FocusPressEventData>| {
            e.stop_propagation();
            e.prevent_default();
            is_dragging.set_if_modified(true);
            if !display_placeholder {
                editable.process_event(EditableEvent::Down {
                    location: e.element_location(),
                    editor_line: EditorLine::SingleParagraph,
                    holder: &holder.read(),
                });
            }
            a11y_id.request_focus();
        };

        let on_global_pointer_move = move |e: Event<PointerEventData>| {
            if a11y_id.is_focused() && *is_dragging.read() {
                let mut location = e.global_location();
                location.x -= area.read().min_x() as f64;
                location.y -= area.read().min_y() as f64;
                editable.process_event(EditableEvent::Move {
                    location,
                    editor_line: EditorLine::SingleParagraph,
                    holder: &holder.read(),
                });
            }
        };

        let on_pointer_enter = move |_| {
            *hovering.write() = true;
            Cursor::set(CursorIcon::Text);
        };

        let on_pointer_leave = move |_| {
            if *hovering.read() {
                Cursor::set(CursorIcon::default());
                *hovering.write() = false;
            }
        };

        let on_global_pointer_press = move |_: Event<PointerEventData>| {
            if *hovering.read() || a11y_id.is_focused() {
                editable.process_event(EditableEvent::Release);
            }
            if a11y_id.is_focused() {
                if *is_dragging.read() {
                    is_dragging.set(false);
                } else {
                    a11y_id.request_unfocus();
                }
            }
        };

        let on_pointer_press = move |e: Event<PointerEventData>| {
            e.stop_propagation();
            e.prevent_default();
            if *hovering.read() || a11y_id.is_focused() {
                editable.process_event(EditableEvent::Release);
            }
            if a11y_id.is_focused() {
                is_dragging.set_if_modified(false);
            }
        };

        let is_focused = focus() != Focus::Not;
        let (bg, cursor_index, text_selection) = if is_focused {
            (
                self.colors.tertiary,
                Some(editable.editor().read().cursor_pos()),
                editable
                    .editor()
                    .read()
                    .get_visible_selection(EditorLine::SingleParagraph),
            )
        } else {
            (self.colors.surface_tertiary, None, None)
        };

        let border = if focus().is_focused() {
            Border::new()
                .fill(self.colors.primary)
                .width(1.5)
                .alignment(BorderAlignment::Inner)
        } else {
            Border::new()
                .fill(self.colors.border)
                .width(1.)
                .alignment(BorderAlignment::Inner)
        };

        let text_color = if display_placeholder {
            self.colors.text_placeholder
        } else {
            self.colors.text_secondary
        };

        rect()
            .a11y_id(a11y_id)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::TextInput)
            .on_key_up(on_key_up)
            .on_key_down(on_key_down)
            .on_focus_press(on_input_focus_press)
            .on_ime_preedit(on_ime_preedit)
            .on_pointer_press(on_pointer_press)
            .on_global_pointer_press(on_global_pointer_press)
            .on_global_pointer_move(on_global_pointer_move)
            .on_pointer_enter(on_pointer_enter)
            .on_pointer_leave(on_pointer_leave)
            .width(Size::flex(1.))
            .height(Size::fill())
            .background(bg)
            .border(border)
            .corner_radius(6.)
            .content(Content::Flex)
            .child(
                ScrollView::new()
                    .width(Size::fill())
                    .height(Size::fill())
                    .direction(Direction::Vertical)
                    .show_scrollbar(true)
                    .child(
                        paragraph()
                            .holder(holder.read().clone())
                            .on_sized(move |e: Event<SizedEventData>| {
                                area.set_if_modified(e.area);
                            })
                            .width(Size::fill())
                            .on_focus_press(on_focus_press)
                            .margin(Gaps::new(8., 10., 8., 10.))
                            .cursor_index(cursor_index)
                            .cursor_color(self.colors.text_primary)
                            .color(text_color)
                            .font_size(13.)
                            .highlights(text_selection.map(|h| vec![h]))
                            .maybe(display_placeholder, |el| {
                                el.span(self.placeholder.to_string())
                            })
                            .maybe(!display_placeholder, |el| {
                                let editor = editable.editor().read();
                                if editor.has_preedit() {
                                    let (b, p, a) = editor.preedit_text_segments();
                                    el.span(b)
                                        .span(
                                            Span::new(p).text_decoration(TextDecoration::Underline),
                                        )
                                        .span(a)
                                } else {
                                    el.span(editor.rope().to_string())
                                }
                            }),
                    ),
            )
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_input_height_grows_and_clamps() {
        assert_eq!(compute_chat_input_height(""), 40.0);
        assert_eq!(compute_chat_input_height("bonjour"), 40.0);
        let two_lines = compute_chat_input_height("ligne 1\nligne 2");
        assert!(
            two_lines > 40.0 && two_lines < 180.0,
            "two_lines={two_lines}"
        );
        let long_single = "a".repeat(160);
        assert!(
            compute_chat_input_height(&long_single) > 40.0,
            "long single line should grow"
        );
        let huge = "ligne\n".repeat(30);
        assert_eq!(compute_chat_input_height(&huge), 180.0);
    }

    #[test]
    fn inline_markdown_segments_split_bold_italic_and_code() {
        let segs = parse_inline_segments("Lance `cargo test` avec **attention** et *calme*");
        assert_eq!(
            segs,
            vec![
                InlineSeg::Plain("Lance ".to_string()),
                InlineSeg::Code("cargo test".to_string()),
                InlineSeg::Plain(" avec ".to_string()),
                InlineSeg::Bold("attention".to_string()),
                InlineSeg::Plain(" et ".to_string()),
                InlineSeg::Italic("calme".to_string()),
            ]
        );
    }

    #[test]
    fn parse_markdown_blocks_never_loops_on_edge_cases() {
        let audit = "\
##### Sous-section niveau 5\n\
#tag-sans-espace\n\
| colonne | sans séparateur |\n\
\n\
| A | B |\n\
| --- | --- |\n\
| 1 | 2 |\n\
\n\
$ php -v\n\
\n\
```bash\n\
composer install\n\
```\n";
        let blocks = parse_markdown_blocks(audit);
        assert!(
            matches!(
                blocks.as_slice(),
                [
                    MdBlock::TextSection(_),
                    MdBlock::Table(_),
                    MdBlock::CommandLine(_),
                    MdBlock::CodeBlock { .. }
                ]
            ),
            "unexpected blocks: {blocks:?}"
        );
    }
}
