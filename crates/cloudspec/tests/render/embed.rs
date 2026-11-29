//! `render html --embeddable`: the page carries the embed mode in its head and is otherwise the
//! page `render html` writes; the mode drops the inner scroll panes, sizes the frame through a
//! message the documentation site listens for, and loads nothing.

use super::render_file;
use crate::{fixtures, fx};

const STYLE_OPEN: &str = "<style id=\"cloudspec-embed\">\n";
const SCRIPT_CLOSE: &str = "</script>\n";

fn pages(name: &str) -> (String, String) {
    let arch = fx(super::ARCH);
    let (plain, _) = render_file(&format!("{name}-plain"), &arch, &[]);
    let (framed, _) = render_file(&format!("{name}-framed"), &arch, &["--embeddable"]);
    (plain, framed)
}

/// The embed block of a page: from its style to the end of its script.
fn block(page: &str) -> (usize, usize) {
    let start = page
        .find(STYLE_OPEN)
        .expect("the page carries the embed style");
    let script = page[start..]
        .find("<script id=\"cloudspec-embed-script\">")
        .expect("the page carries the embed script")
        + start;
    let end = page[script..].find(SCRIPT_CLOSE).unwrap() + script + SCRIPT_CLOSE.len();
    (start, end)
}

#[test]
fn an_embeddable_page_is_the_page_with_the_embed_mode_at_the_end_of_its_head() {
    let (plain, framed) = pages("embed-same");
    assert!(
        !plain.contains("cloudspec-embed"),
        "a page without --embeddable has no embed mode"
    );
    let (start, end) = block(&framed);
    assert!(
        framed[end..].starts_with("</head>"),
        "the block ends the head"
    );
    let rest = format!("{}{}", &framed[..start], &framed[end..]);
    assert!(
        rest == plain,
        "without its block the page is the page render html writes"
    );
}

#[test]
fn the_embed_mode_drops_every_inner_scroll_pane_of_the_page() {
    let (_, framed) = pages("embed-panes");
    let (start, end) = block(&framed);
    let style = &framed[start..end];
    for rule in [
        "html.embedded, html.embedded body { overflow: hidden;",
        "html.embedded .graph-view { max-height: none; overflow: hidden; }",
        "html.embedded .table-wrap, html.embedded .table-wrap.scroll-y { max-height: none; overflow: visible;",
    ] {
        assert!(style.contains(rule), "the embed style has {rule}");
    }
}

#[test]
fn the_embed_script_posts_the_message_the_documentation_site_listens_for() {
    let (_, framed) = pages("embed-message");
    let (start, end) = block(&framed);
    let message = "cloudspec-drawing-height";
    assert!(framed[start..end].contains(&format!("type: \"{message}\"")));
    let host = std::fs::read_to_string(fixtures().join("../website/src/drawing-frames.ts"))
        .expect("the site's frame sizer website/src/drawing-frames.ts");
    assert!(
        host.contains(&format!("'{message}'")),
        "the site listens for {message}"
    );
}

#[test]
fn the_embed_mode_loads_nothing() {
    let (_, framed) = pages("embed-no-url");
    let (start, end) = block(&framed);
    let added = &framed[start..end];
    for loader in [
        "http://",
        "https://",
        "<link ",
        " src=",
        "@import",
        "fetch(",
        "XMLHttpRequest",
    ] {
        assert!(!added.contains(loader), "{loader} in the embed mode");
    }
}
