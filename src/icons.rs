//! Inline Lucide-style icons. Raw SVG bytes mean the app needs no asset source.

use gpui_kit::component::Icon;
use gpui_kit::*;

fn wrap(inner: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" \
         stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\" \
         stroke-linejoin=\"round\">{inner}</svg>"
    )
}

fn body(name: &str) -> &'static str {
    match name {
        "sun" => "<circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41\"/>",
        "list" => "<path d=\"M9 6h11M9 12h11M9 18h11\"/><circle cx=\"4.6\" cy=\"6\" r=\"1.2\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"4.6\" cy=\"12\" r=\"1.2\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"4.6\" cy=\"18\" r=\"1.2\" fill=\"currentColor\" stroke=\"none\"/>",
        "chart" => "<path d=\"M4 19V9M10 19V5M16 19v-7M22 19V3\"/>",
        "smile" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M8.5 14.5c1.2-1.2 2.3-1.8 3.5-1.8s2.3.6 3.5 1.8\"/><circle cx=\"9\" cy=\"9.5\" r=\".9\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"9.5\" r=\".9\" fill=\"currentColor\" stroke=\"none\"/>",
        "trend" => "<path d=\"M3 17l5-6 4 3 5-7 4 4\"/>",
        "search" => "<circle cx=\"11\" cy=\"11\" r=\"6.5\"/><path d=\"M16 16l4.5 4.5\"/>",
        "calendar" => "<rect x=\"3\" y=\"5\" width=\"18\" height=\"16\" rx=\"4\"/><path d=\"M8 3v4M16 3v4M3 10h18\"/>",
        "plus" => "<path d=\"M12 5v14M5 12h14\"/>",
        "minus" => "<path d=\"M5 12h14\"/>",
        "arrow" => "<path d=\"M5 12h14M13 6l6 6-6 6\"/>",
        "check" => "<path d=\"M20 6L9 17l-5-5\"/>",
        "x" => "<path d=\"M18 6L6 18M6 6l12 12\"/>",
        "clock" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M12 7v5l3 2\"/>",
        "star" => "<path d=\"M12 3l2.7 5.5 6 .9-4.4 4.3 1 6-5.3-2.8L6.7 19.7l1-6L3.3 9.4l6-.9z\"/>",
        "flame" => "<path d=\"M12 22c4 0 7-2.7 7-6.5 0-3-2-5-3.5-6.5C14 7.5 13 5.5 13 3c-2 2-3 4-3 6 0 1.5.5 2.5 1 3-1.5 0-3-1-4-3-1.5 2-3 4.5-3 6.5C4 19.3 8 22 12 22z\"/>",
        "settings" => "<circle cx=\"12\" cy=\"12\" r=\"3.2\"/><path d=\"M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9V9c.2.6.7 1 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z\"/>",
        "moon" => "<path d=\"M21 12.8A9 9 0 1 1 11.2 3 7 7 0 0 0 21 12.8z\"/>",
        "trash" => "<path d=\"M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14\"/>",
        "pencil" => "<path d=\"M12 20h9\"/><path d=\"M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z\"/>",
        "panel" => "<rect x=\"3\" y=\"4\" width=\"18\" height=\"16\" rx=\"3\"/><path d=\"M15 4v16\"/>",
        "command" => "<path d=\"M9 9V6a3 3 0 1 0-3 3h3zm0 0h6m-6 0v6m6-6h3a3 3 0 1 0-3-3v3zm0 0v6m0 0h3a3 3 0 1 1-3 3v-3zm0 0H9m0 0H6a3 3 0 1 1 3 3v-3z\"/>",
        "book" => "<path d=\"M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5z\"/><path d=\"M4 20.5A2.5 2.5 0 0 1 6.5 18H20\"/>",
        "route" => "<circle cx=\"6\" cy=\"19\" r=\"2\"/><circle cx=\"18\" cy=\"5\" r=\"2\"/><path d=\"M8 19h6a4 4 0 0 0 0-8H9a4 4 0 0 1 0-8h5\"/>",
        "pin" => "<path d=\"M9 4h6l-1 6 3 3v2H7v-2l3-3z\"/><path d=\"M12 15v6\"/>",
        "paperclip" => "<path d=\"M20 11.5l-7.8 7.8a5 5 0 0 1-7-7L13 4.5a3.4 3.4 0 0 1 4.8 4.8l-7.6 7.6a1.8 1.8 0 0 1-2.5-2.5l7-7\"/>",
        "sync" => "<path d=\"M20 7h-6V1\"/><path d=\"M20 7a8 8 0 0 0-14-3L4 7\"/><path d=\"M4 17h6v6\"/><path d=\"M4 17a8 8 0 0 0 14 3l2-3\"/>",
        "info" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M12 11v6\"/><circle cx=\"12\" cy=\"7.5\" r=\".9\" fill=\"currentColor\" stroke=\"none\"/>",
        "grid" => "<rect x=\"3\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"3\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"3\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/><rect x=\"14\" y=\"14\" width=\"7\" height=\"7\" rx=\"1.5\"/>",
        "layers" => "<path d=\"M12 3l9 5-9 5-9-5 9-5z\"/><path d=\"M3 13l9 5 9-5\"/><path d=\"M3 17.5l9 5 9-5\"/>",
        "user" => "<circle cx=\"12\" cy=\"8\" r=\"4\"/><path d=\"M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5\"/>",
        "alert" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M12 7.5v5.5\"/><circle cx=\"12\" cy=\"16.6\" r=\".9\" fill=\"currentColor\" stroke=\"none\"/>",
        "arrow-right" => "<path d=\"M4 12h15M13 6l6 6-6 6\"/>",
        "arrow-left" => "<path d=\"M20 12H5M11 6l-6 6 6 6\"/>",
        "board" => "<rect x=\"3\" y=\"4\" width=\"18\" height=\"16\" rx=\"3\"/><path d=\"M9 4v16M15 4v16\"/>",
        "play" => "<path d=\"M8 5.5v13l11-6.5z\"/>",
        "pause" => "<path d=\"M9 5v14M15 5v14\"/>",
        "tag" => "<path d=\"M20 12.5L12.5 20 4 11.5V5h6.5L20 12.5z\"/><circle cx=\"8.2\" cy=\"8.2\" r=\"1.2\" fill=\"currentColor\" stroke=\"none\"/>",
        "note" => "<path d=\"M5 3h9l5 5v13H5z\"/><path d=\"M14 3v5h5M8 12h8M8 16h5\"/>",
        "grip" => "<circle cx=\"9\" cy=\"7\" r=\"1.1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"7\" r=\"1.1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"9\" cy=\"12\" r=\"1.1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"12\" r=\"1.1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"9\" cy=\"17\" r=\"1.1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"17\" r=\"1.1\" fill=\"currentColor\" stroke=\"none\"/>",
        _ => "",
    }
}

pub fn icon(name: &str, size: f32, color: Hsla) -> impl IntoElement {
    let svg = wrap(body(name));
    Icon::default()
        .data(svg.as_bytes())
        .w(px(size))
        .h(px(size))
        .text_color(color)
}
