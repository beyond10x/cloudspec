//! `render html --embeddable`: the page as it is, plus a style and a script in its head that
//! act only when the page is shown in a frame of another page.
//!
//! Framed, the page drops its inner scroll panes (the graph's view, the tables' boxes), fits the
//! graph to its width, hides the heading and summary its host already shows, pads its cards on
//! the spacing scale of the documentation site, follows the theme, canvas, surfaces, text and fonts
//! of its host when the host is of the same origin, and posts its height to the host
//! (`{type: "cloudspec-drawing-height", height}`), so the host sizes the frame to the page and
//! nothing scrolls but the host. Opened alone, the page is unchanged.

/// The style of a framed page.
pub const STYLE: &str = include_str!("embed.css");
/// The script that marks a framed page, follows the host's theme and posts the height.
pub const SCRIPT: &str = include_str!("embed.js");

/// The page with the embed style and script at the end of its head; a page without a head is
/// refused.
pub fn embeddable(page: &str) -> Result<String, String> {
    let at = page
        .find("</head>")
        .ok_or_else(|| "render: the page has no </head> to put the embed mode in".to_string())?;
    let mut out = String::with_capacity(page.len() + STYLE.len() + SCRIPT.len() + 64);
    out.push_str(&page[..at]);
    out.push_str("<style id=\"cloudspec-embed\">\n");
    out.push_str(STYLE);
    out.push_str("</style>\n<script id=\"cloudspec-embed-script\">\n");
    out.push_str(SCRIPT);
    out.push_str("</script>\n");
    out.push_str(&page[at..]);
    Ok(out)
}
