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
        "ban" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M5.6 5.6l12.8 12.8\"/>",
        "palette" => "<path d=\"M12 3a9 9 0 1 0 0 18c1.2 0 2-.8 2-1.8 0-.6-.2-1.1-.6-1.5-.3-.4-.5-.8-.5-1.2 0-1 .8-1.7 1.8-1.7H16a5 5 0 0 0 5-5C21 5.8 17 3 12 3z\"/><circle cx=\"7.5\" cy=\"10.5\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"10.5\" cy=\"7\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"7.5\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/>",
        "flower" => "<circle cx=\"12\" cy=\"12\" r=\"2.2\"/><path d=\"M12 9.8C10 7.5 9.5 5.5 12 3c2.5 2.5 2 4.5 0 6.8zM14.2 12c2.3-2 4.3-2.5 6.8 0-2.5 2.5-4.5 2-6.8 0zM12 14.2c2 2.3 2.5 4.3 0 6.8-2.5-2.5-2-4.5 0-6.8zM9.8 12c-2.3 2-4.3 2.5-6.8 0 2.5-2.5 4.5-2 6.8 0z\"/>",
        "run" => "<circle cx=\"14.5\" cy=\"4.5\" r=\"1.8\"/><path d=\"M8 21l3.5-6.5L9 12l-2.5 2M9 12l3-4 3 2 2.5.5M12.5 14.5L16 17l1.5 3.5\"/>",
        "music" => "<path d=\"M9 18V5l10-2v13\"/><circle cx=\"6.5\" cy=\"18\" r=\"2.5\"/><circle cx=\"16.5\" cy=\"16\" r=\"2.5\"/>",
        "users" => "<circle cx=\"9\" cy=\"8\" r=\"3.2\"/><path d=\"M3 20c0-3.2 2.7-5.2 6-5.2s6 2 6 5.2\"/><path d=\"M16 5.2a3.2 3.2 0 0 1 0 6.2M18 14.8c2 .7 3.5 2.3 3.5 5\"/>",
        "coin" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M14.5 8.5c-.5-.8-1.5-1.2-2.5-1.2-1.5 0-2.5.8-2.5 2s1 1.7 2.5 2 2.5.8 2.5 2-1 2-2.5 2c-1 0-2-.4-2.5-1.2M12 5.5v13\"/>",
        "heart" => "<path d=\"M12 20.5S3.5 15.5 3.5 9.5A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8.5 2.5c0 6-8.5 11-8.5 11z\"/>",
        "briefcase" => "<rect x=\"3\" y=\"7\" width=\"18\" height=\"13\" rx=\"2.5\"/><path d=\"M9 7V5a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2M3 12.5h18\"/>",
        "apple" => "<path d=\"M12 7c-2.5-2-6-1-6 3 0 4 2.5 9 4.5 9 1 0 1.5-.5 2.5-.5s1.5.5 2.5.5c2 0 4.5-5 4.5-9 0-4-3.5-5-6-3\"/><path d=\"M12 7c0-2 1-3.5 3-4\"/>",
        "home" => "<path d=\"M3 11l9-8 9 8\"/><path d=\"M5.5 9.5V20h13V9.5\"/><path d=\"M10 20v-6h4v6\"/>",
        "mountain" => "<path d=\"M2 20l7-13 4 7 2-3 7 9z\"/><path d=\"M7 11l2 2 2-2\"/>",
        "dots" => "<circle cx=\"5\" cy=\"12\" r=\"1.4\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"12\" cy=\"12\" r=\"1.4\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"19\" cy=\"12\" r=\"1.4\" fill=\"currentColor\" stroke=\"none\"/>",
        "film" => "<rect x=\"3\" y=\"4\" width=\"18\" height=\"16\" rx=\"2\"/><path d=\"M7 4v16M17 4v16M3 9h4M17 9h4M3 15h4M17 15h4\"/>",
        "coffee" => "<path d=\"M4 8h13v7a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z\"/><path d=\"M17 9h2a3 3 0 0 1 0 6h-2M8 3v2M12 3v2\"/>",
        "leaf" => "<path d=\"M5 19c0-9 6-15 15-15 0 9-6 15-15 15z\"/><path d=\"M5 19c3-5 7-9 11-11\"/>",
        "code" => "<path d=\"M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14\"/>",
        "camera" => "<path d=\"M4 8h3l1.5-2h7L17 8h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z\"/><circle cx=\"12\" cy=\"13\" r=\"3.5\"/>",
        "gamepad" => "<path d=\"M7 8h10a5 5 0 0 1 4.5 7l-1 2a2 2 0 0 1-3.4.4L15 15H9l-2.1 2.4a2 2 0 0 1-3.4-.4l-1-2A5 5 0 0 1 7 8z\"/><path d=\"M8 11v4M6 13h4\"/><circle cx=\"16\" cy=\"11.5\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"18\" cy=\"14\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/>",
        "gift" => "<rect x=\"3\" y=\"8\" width=\"18\" height=\"4\" rx=\"1\"/><path d=\"M5 12v8h14v-8M12 8v12\"/><path d=\"M12 8C9 8 7 6.8 7 5a2 2 0 0 1 4-1c1 1 1 2 1 4zM12 8c3 0 5-1.2 5-3a2 2 0 0 0-4-1c-1 1-1 2-1 4z\"/>",
        "globe" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18\"/>",
        "pen" => "<path d=\"M4 20l4-1L19 8l-3-3L5 16z\"/><path d=\"M14 7l3 3\"/>",
        "phone" => "<rect x=\"7\" y=\"2.5\" width=\"10\" height=\"19\" rx=\"2\"/><path d=\"M11 18.5h2\"/>",
        "cloud" => "<path d=\"M7 18h10a4 4 0 0 0 .8-7.9A6 6 0 0 0 6.2 8.7 4.7 4.7 0 0 0 7 18z\"/>",
        "target" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><circle cx=\"12\" cy=\"12\" r=\"5\"/><circle cx=\"12\" cy=\"12\" r=\"1.2\" fill=\"currentColor\" stroke=\"none\"/>",
        "compass" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M15.5 8.5l-2 5-5 2 2-5z\"/>",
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
        "shapes" => "<path d=\"M8.5 3.5l4.5 8H4z\"/><rect x=\"13.5\" y=\"13.5\" width=\"7\" height=\"7\" rx=\"1.5\"/><circle cx=\"7\" cy=\"17\" r=\"4\"/>",
        "folder" => "<path d=\"M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z\"/>",
        "file" => "<path d=\"M6 3h8l4 4v14H6z\"/><path d=\"M14 3v4h4\"/>",
        "graduation" => "<path d=\"M2 9l10-5 10 5-10 5z\"/><path d=\"M6 11.5V17c0 1.5 2.7 3 6 3s6-1.5 6-3v-5.5\"/><path d=\"M22 9v6\"/>",
        "dumbbell" => "<rect x=\"2\" y=\"9.5\" width=\"3\" height=\"5\" rx=\"1\"/><rect x=\"5\" y=\"7\" width=\"3\" height=\"10\" rx=\"1\"/><rect x=\"16\" y=\"7\" width=\"3\" height=\"10\" rx=\"1\"/><rect x=\"19\" y=\"9.5\" width=\"3\" height=\"5\" rx=\"1\"/><path d=\"M8 12h8\"/>",
        "bed" => "<path d=\"M3 18V6M3 14h18v4M21 18v-5a3 3 0 0 0-3-3h-8v4\"/><circle cx=\"7\" cy=\"10.5\" r=\"1.8\"/>",
        "wrench" => "<path d=\"M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z\"/>",
        "rocket" => "<path d=\"M12 15l-3-3c1-5 4.5-8.5 10-9 .5 5.5-3 9-9 10z\"/><path d=\"M9 12l-4 1-2 2 5 1M12 15l-1 4-2 2-1-5\"/><circle cx=\"15\" cy=\"9\" r=\"1.4\"/>",
        "bulb" => "<path d=\"M9 18h6M10 21h4M8.5 15.5a6 6 0 1 1 7 0c-.8.6-1.5 1.4-1.5 2.5h-4c0-1.1-.7-1.9-1.5-2.5z\"/>",
        "trophy" => "<path d=\"M8 4h8v5a4 4 0 0 1-8 0z\"/><path d=\"M8 6H5a3 3 0 0 0 3 3M16 6h3a3 3 0 0 1-3 3M12 13v4M8.5 20h7M9 17h6l1 3H8z\"/>",
        "medal" => "<circle cx=\"12\" cy=\"14\" r=\"5\"/><path d=\"M8 3l2 5M16 3l-2 5M12 12l.8 1.6 1.7.2-1.2 1.2.3 1.7-1.6-.9-1.6.9.3-1.7-1.2-1.2 1.7-.2z\"/>",
        "cake" => "<path d=\"M4 20h16V12H4z\"/><path d=\"M4 15c1.5 1.2 3 1.2 4.5 0s3-1.2 4.5 0 3 1.2 4.5 0 2.2-.9 2.5-.7M12 12V8M8 12V9M16 12V9\"/><circle cx=\"12\" cy=\"6\" r=\"1\"/><circle cx=\"8\" cy=\"7\" r=\"1\"/><circle cx=\"16\" cy=\"7\" r=\"1\"/>",
        "utensils" => "<path d=\"M6 3v7a2 2 0 0 0 4 0V3M8 3v18M17 3c-1.8 1.5-2.5 4-2.5 6.5 0 1.8 1 3 2.5 3v8.5M17 3v18\"/>",
        "car" => "<path d=\"M4 15l1.5-5.5A2 2 0 0 1 7.4 8h9.2a2 2 0 0 1 1.9 1.5L20 15\"/><rect x=\"3\" y=\"14\" width=\"18\" height=\"4\" rx=\"1.5\"/><circle cx=\"7\" cy=\"18\" r=\"1.6\"/><circle cx=\"17\" cy=\"18\" r=\"1.6\"/>",
        "bike" => "<circle cx=\"6\" cy=\"17\" r=\"3.5\"/><circle cx=\"18\" cy=\"17\" r=\"3.5\"/><path d=\"M6 17l4-8h5l3 8M9 9h6M12 17l3-8M15 6h2\"/>",
        "plane" => "<path d=\"M21 3L3 10.5l7 2.8L13 21z\"/><path d=\"M10 13.3L21 3\"/>",
        "map" => "<path d=\"M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z\"/><path d=\"M9 4v14M15 6v14\"/>",
        "flag" => "<path d=\"M5 21V4M5 4h11l-2 4 2 4H5\"/>",
        "shield" => "<path d=\"M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z\"/><path d=\"M9 12l2.2 2.2L15.5 10\"/>",
        "bell" => "<path d=\"M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z\"/><path d=\"M10 21a2 2 0 0 0 4 0\"/>",
        "mail" => "<rect x=\"3\" y=\"5\" width=\"18\" height=\"14\" rx=\"2.5\"/><path d=\"M4 7l8 6 8-6\"/>",
        "chat" => "<path d=\"M4 5h16a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H9l-5 4V6a1 1 0 0 1 1-1z\"/>",
        "headphones" => "<path d=\"M4 14v-2a8 8 0 0 1 16 0v2\"/><rect x=\"3\" y=\"13\" width=\"4\" height=\"7\" rx=\"1.5\"/><rect x=\"17\" y=\"13\" width=\"4\" height=\"7\" rx=\"1.5\"/>",
        "tv" => "<rect x=\"3\" y=\"5\" width=\"18\" height=\"12\" rx=\"2\"/><path d=\"M8 21h8M12 17v4\"/>",
        "mic" => "<rect x=\"9\" y=\"3\" width=\"6\" height=\"11\" rx=\"3\"/><path d=\"M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3M9 21h6\"/>",
        "laptop" => "<rect x=\"4\" y=\"5\" width=\"16\" height=\"10\" rx=\"1.5\"/><path d=\"M2 19h20l-2-4H4z\"/>",
        "terminal" => "<rect x=\"3\" y=\"4\" width=\"18\" height=\"16\" rx=\"2\"/><path d=\"M7 9l3 3-3 3M12.5 15H17\"/>",
        "database" => "<ellipse cx=\"12\" cy=\"6\" rx=\"8\" ry=\"3\"/><path d=\"M4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6\"/>",
        "megaphone" => "<path d=\"M4 10v4l12 5V5z\"/><path d=\"M16 8a4 4 0 0 1 0 8M6 14v4h3\"/>",
        "store" => "<path d=\"M4 9l1.5-5h13L20 9M4 9v11h16V9M4 9a2.7 2.7 0 0 0 5.3 0 2.7 2.7 0 0 0 5.4 0A2.7 2.7 0 0 0 20 9\"/>",
        "wallet" => "<path d=\"M4 7a2 2 0 0 1 2-2h12v4\"/><rect x=\"4\" y=\"7\" width=\"17\" height=\"13\" rx=\"2.5\"/><path d=\"M16 13.5h2\"/>",
        "piggy" => "<path d=\"M5 12a6 6 0 0 1 6-6h3a6 6 0 0 1 5.5 3.5L21 11v3h-2v3h-3v-2h-3v2H9v-2.5A6 6 0 0 1 5 12z\"/><circle cx=\"8\" cy=\"10.5\" r=\".9\" fill=\"currentColor\" stroke=\"none\"/><path d=\"M11 7.5h4\"/><circle cx=\"12\" cy=\"4\" r=\"1.5\"/>",
        "scale" => "<path d=\"M12 3v18M7 21h10M5 7h14M5 7l-3 7h6zM19 7l-3 7h6zM12 5l7 2M12 5L5 7\"/>",
        "bank" => "<path d=\"M3 10l9-6 9 6M4 10h16M6 10v8M10 10v8M14 10v8M18 10v8M3 21h18\"/>",
        "stethoscope" => "<path d=\"M6 4v5a4 4 0 0 0 8 0V4M10 13v3a5 5 0 0 0 10 0v-2\"/><circle cx=\"20\" cy=\"11.5\" r=\"2\"/><circle cx=\"6\" cy=\"4\" r=\"1\"/><circle cx=\"14\" cy=\"4\" r=\"1\"/>",
        "pill" => "<rect x=\"3\" y=\"8.5\" width=\"18\" height=\"7\" rx=\"3.5\" transform=\"rotate(-45 12 12)\"/><path d=\"M8.5 8.5l7 7\"/>",
        "droplet" => "<path d=\"M12 3s6 6.5 6 11a6 6 0 0 1-12 0c0-4.5 6-11 6-11z\"/>",
        "sparkles" => "<path d=\"M12 3l1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8zM5 15l.6 1.6L7 17l-1.4.6L5 19l-.6-1.4L3 17l1.4-.4z\"/>",
        "wand" => "<path d=\"M4 20L15 9M13 5l1 2 2 1-2 1-1 2-1-2-2-1 2-1zM19 11l.6 1.4L21 13l-1.4.6L19 15l-.6-1.4L17 13l1.4-.6z\"/>",
        "dice" => "<rect x=\"4\" y=\"4\" width=\"16\" height=\"16\" rx=\"3\"/><circle cx=\"8.5\" cy=\"8.5\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15.5\" cy=\"15.5\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"12\" cy=\"12\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15.5\" cy=\"8.5\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"8.5\" cy=\"15.5\" r=\"1\" fill=\"currentColor\" stroke=\"none\"/>",
        "puzzle" => "<path d=\"M10 4a2 2 0 1 1 4 0v1h3a1 1 0 0 1 1 1v3h1a2 2 0 1 1 0 4h-1v4a1 1 0 0 1-1 1h-4v-1a2 2 0 1 0-4 0v1H5a1 1 0 0 1-1-1v-4H3a2 2 0 1 1 0-4h1V6a1 1 0 0 1 1-1h5z\"/>",
        "crown" => "<path d=\"M4 8l4 4 4-7 4 7 4-4-2 11H6z\"/><path d=\"M6 19h12\"/>",
        "gem" => "<path d=\"M7 4h10l4 6-9 11L3 10z\"/><path d=\"M3 10h18M9.5 10L12 21l2.5-11L12 4z\"/>",
        "anchor" => "<circle cx=\"12\" cy=\"5\" r=\"2\"/><path d=\"M12 7v14M5 12H2a10 10 0 0 0 20 0h-3M8 12h8\"/>",
        "tent" => "<path d=\"M12 4L2 20h20z\"/><path d=\"M12 4L9 20M12 4l3 16\"/>",
        "paw" => "<circle cx=\"7\" cy=\"9\" r=\"2\"/><circle cx=\"12\" cy=\"6.5\" r=\"2\"/><circle cx=\"17\" cy=\"9\" r=\"2\"/><path d=\"M8 15.5c0-2.5 1.8-4.5 4-4.5s4 2 4 4.5c0 2-1.5 3-2.7 3-.7 0-1-.5-1.3-.5s-.6.5-1.3.5C9.5 18.5 8 17.5 8 15.5z\"/>",
        "tree" => "<path d=\"M12 3l5 6h-3l4 6H6l4-6H7z\"/><path d=\"M12 15v6\"/>",
        "sprout" => "<path d=\"M12 21v-9\"/><path d=\"M12 12C7 12 4 9 4 5c4 0 8 2 8 7zM12 14c5 0 8-3 8-7-4 0-8 2-8 7z\"/>",
        "key" => "<circle cx=\"8\" cy=\"15\" r=\"4\"/><path d=\"M11 12l9-9M16 7l3 3M14 9l2 2\"/>",
        "lock" => "<rect x=\"5\" y=\"11\" width=\"14\" height=\"10\" rx=\"2\"/><path d=\"M8 11V8a4 4 0 0 1 8 0v3\"/>",
        "swim" => "<circle cx=\"17\" cy=\"7\" r=\"1.8\"/><path d=\"M3 16c2-1.5 4-1.5 6 0s4 1.5 6 0 4-1.5 6 0M4 12l5-4 4 3 4-2\"/>",
        "basketball" => "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M3 12h18M12 3v18M5.5 5.5c3 3 3 10 0 13M18.5 5.5c-3 3-3 10 0 13\"/>",
        "chess" => "<path d=\"M8 20h8M9 17h6M10 13c-1-2 1-4 2-4s3 2 2 4M12 9V6M9.5 6h5\"/>",
        "sword" => "<path d=\"M14.5 3.5L20.5 3l-.5 6-9 9-2.5-2.5z\"/><path d=\"M8.5 15.5l-4 4M6 13l5 5\"/>",
        "sunrise" => "<path d=\"M3 18h18M6 18a6 6 0 0 1 12 0M12 3v4M5 8l2 2M19 8l-2 2M2 14h2M20 14h2\"/>",
        "rainbow" => "<path d=\"M3 19a9 9 0 0 1 18 0M6.5 19a5.5 5.5 0 0 1 11 0M10 19a2 2 0 0 1 4 0\"/>",
        "library" => "<rect x=\"4\" y=\"4\" width=\"4\" height=\"16\" rx=\"1\"/><rect x=\"10\" y=\"4\" width=\"4\" height=\"16\" rx=\"1\"/><path d=\"M16.5 5l3.5 14.5\"/>",
        "language" => "<path d=\"M4 5h10M9 3v2c0 4-2.5 7-5.5 8M6.5 8c1 2 2.5 3.5 4.5 4.5M13 20l4-10 4 10M14.5 16.5h5\"/>",
        "calculator" => "<rect x=\"5\" y=\"3\" width=\"14\" height=\"18\" rx=\"2\"/><rect x=\"8\" y=\"6\" width=\"8\" height=\"3\" rx=\".6\"/><circle cx=\"9\" cy=\"13\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"12\" cy=\"13\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"13\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"9\" cy=\"17\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"12\" cy=\"17\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"17\" r=\".8\" fill=\"currentColor\" stroke=\"none\"/>",
        "shirt" => "<path d=\"M8 4l-5 4 3 4 2-1.5V20h8v-9.5L18 12l3-4-5-4-2 2h-4z\"/>",
        "scissors" => "<circle cx=\"6\" cy=\"6\" r=\"3\"/><circle cx=\"6\" cy=\"18\" r=\"3\"/><path d=\"M8.5 7.5L20 18M8.5 16.5L20 6M8.5 12h2\"/>",
        "chevron-right" => "<path d=\"M9 6l6 6-6 6\"/>",
        "copy" => "<rect x=\"9\" y=\"9\" width=\"11\" height=\"11\" rx=\"2\"/><path d=\"M5 15V5a2 2 0 0 1 2-2h10\"/>",
        "at" => "<circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8\"/>",
        "chevron-down" => "<path d=\"M6 9l6 6 6-6\"/>",
        _ => "",
    }
}

/// Every glyph that can be chosen as a category icon.
pub const CATEGORY_ICONS: &[&str] = &[
    "dots", "ban", "palette", "check", "flower", "book", "run", "music",
    "users", "coin", "heart", "briefcase", "apple", "home", "mountain", "shapes",
    "folder", "file", "graduation", "dumbbell", "bed", "wrench", "rocket", "bulb",
    "trophy", "medal", "cake", "utensils", "car", "bike", "plane", "map",
    "flag", "shield", "bell", "mail", "chat", "headphones", "tv", "mic",
    "laptop", "terminal", "database", "megaphone", "store", "wallet", "piggy", "scale",
    "bank", "stethoscope", "pill", "droplet", "sparkles", "wand", "dice", "puzzle",
    "crown", "gem", "anchor", "tent", "paw", "tree", "sprout", "key",
    "lock", "swim", "basketball", "chess", "sword", "sunrise", "rainbow", "library",
    "language", "calculator", "shirt", "scissors", "sun", "chart", "smile", "trend",
    "calendar", "star", "flame", "pencil", "command", "route", "pin", "cloud",
    "target", "compass", "globe", "camera", "gift", "gamepad", "film", "coffee",
    "leaf", "code", "pen", "phone", "tag", "note", "layers", "user",
    "clock", "search", "moon", "trash", "settings", "info", "alert",
];


/// Icon families used by the category icon picker.
pub const ICON_GROUPS: &[(&str, &str)] = &[
    ("fitness", "Sports"),
    ("health", "Health"),
    ("food", "Food"),
    ("money", "Money"),
    ("study", "Study"),
    ("work", "Work"),
    ("travel", "Travel"),
    ("home", "Home"),
    ("nature", "Nature"),
    ("media", "Media"),
    ("social", "Social"),
    ("tech", "Tech"),
    ("art", "Art"),
    ("habits", "Habits"),
    ("weather", "Weather"),
    ("symbols", "Symbols"),
];

#[derive(Clone, Copy)]
pub struct IconMeta {
    pub name: &'static str,
    pub groups: &'static str,
    pub keywords: &'static str,
}

/// Searchable metadata for every glyph in `CATEGORY_ICONS`.
pub const ICON_META: &[IconMeta] = &[
    IconMeta { name: "dots", groups: "symbols", keywords: "other more ellipsis misc miscellaneous general custom menu options" },
    IconMeta { name: "ban", groups: "habits symbols", keywords: "quit bad habit stop block forbidden no not allowed prohibit break addiction" },
    IconMeta { name: "palette", groups: "art", keywords: "art paint colour color design draw drawing creative brush hobby craft" },
    IconMeta { name: "check", groups: "work symbols", keywords: "task done tick complete completed yes ok todo finished success" },
    IconMeta { name: "flower", groups: "habits nature health", keywords: "meditation mindfulness yoga lotus zen calm spiritual relax wellness bloom" },
    IconMeta { name: "book", groups: "study media", keywords: "read reading study learn learning library education novel literature pages" },
    IconMeta { name: "run", groups: "fitness", keywords: "sport sports exercise running jogging cardio workout move steps" },
    IconMeta { name: "music", groups: "media", keywords: "song songs audio sound listen listening playlist melody tune entertainment" },
    IconMeta { name: "users", groups: "social", keywords: "people friends community group team family together" },
    IconMeta { name: "coin", groups: "money", keywords: "finance money cash budget currency dollar pay payment expense cost price" },
    IconMeta { name: "heart", groups: "health social symbols", keywords: "love favorite favourite wellness care dating romance like" },
    IconMeta { name: "briefcase", groups: "work", keywords: "job office business career professional bag portfolio" },
    IconMeta { name: "apple", groups: "food health", keywords: "nutrition fruit diet eat eating healthy snack food" },
    IconMeta { name: "home", groups: "home travel", keywords: "house living apartment room interior family personal" },
    IconMeta { name: "mountain", groups: "nature travel", keywords: "outdoor outdoors hike hiking camping adventure peak summit nature" },
    IconMeta { name: "shapes", groups: "art symbols", keywords: "geometry triangle circle square shape forms design" },
    IconMeta { name: "folder", groups: "work tech", keywords: "directory files project organize storage" },
    IconMeta { name: "file", groups: "work tech", keywords: "document page paper doc note" },
    IconMeta { name: "graduation", groups: "study", keywords: "school college university degree education graduate learn study cap" },
    IconMeta { name: "dumbbell", groups: "fitness", keywords: "gym weight weights lift lifting workout exercise strength fitness sport" },
    IconMeta { name: "bed", groups: "home health", keywords: "sleep rest nap bedroom tired night hotel" },
    IconMeta { name: "wrench", groups: "tech work", keywords: "repair fix tool tools maintenance settings mechanic build" },
    IconMeta { name: "rocket", groups: "nature tech travel", keywords: "science space launch startup fast ship future innovation" },
    IconMeta { name: "bulb", groups: "study art", keywords: "idea light think thinking creativity innovation inspiration tip" },
    IconMeta { name: "trophy", groups: "fitness study", keywords: "award win winner prize achievement victory sports competition" },
    IconMeta { name: "medal", groups: "fitness", keywords: "award prize achievement win winner sports competition first" },
    IconMeta { name: "cake", groups: "food social", keywords: "birthday dessert sweet celebrate celebration party bake" },
    IconMeta { name: "utensils", groups: "food", keywords: "eat eating restaurant fork knife cooking cook meal dinner lunch" },
    IconMeta { name: "car", groups: "travel", keywords: "drive driving vehicle auto commute road trip" },
    IconMeta { name: "bike", groups: "fitness travel", keywords: "bicycle cycling cycle ride commute sport sports" },
    IconMeta { name: "plane", groups: "travel", keywords: "flight fly flying airplane airport trip vacation holiday jet" },
    IconMeta { name: "map", groups: "travel", keywords: "location place navigation directions explore atlas" },
    IconMeta { name: "flag", groups: "work symbols", keywords: "mark milestone goal country finish report" },
    IconMeta { name: "shield", groups: "symbols tech", keywords: "security protect safety privacy guard defense" },
    IconMeta { name: "bell", groups: "social symbols", keywords: "notify notification reminder alarm alert ring" },
    IconMeta { name: "mail", groups: "social tech", keywords: "email letter inbox message post contact" },
    IconMeta { name: "chat", groups: "social tech", keywords: "message talk speak conversation comment discuss" },
    IconMeta { name: "headphones", groups: "media", keywords: "audio listen music podcast sound headset" },
    IconMeta { name: "tv", groups: "media", keywords: "television screen watch video show monitor display" },
    IconMeta { name: "mic", groups: "media", keywords: "microphone podcast record speech voice sing karaoke" },
    IconMeta { name: "laptop", groups: "tech work", keywords: "computer pc work office code remote screen" },
    IconMeta { name: "terminal", groups: "tech", keywords: "console shell cli command code developer prompt" },
    IconMeta { name: "database", groups: "tech", keywords: "data storage server sql backup archive" },
    IconMeta { name: "megaphone", groups: "work social", keywords: "announce announcement marketing promote advertise" },
    IconMeta { name: "store", groups: "money home", keywords: "shop shopping market buy sell retail business commerce" },
    IconMeta { name: "wallet", groups: "money", keywords: "cash card pay payment budget finance purse" },
    IconMeta { name: "piggy", groups: "money", keywords: "save savings bank savings goal budget invest" },
    IconMeta { name: "scale", groups: "money symbols", keywords: "balance justice law weight compare fair finance" },
    IconMeta { name: "bank", groups: "money", keywords: "finance institution building government money loan" },
    IconMeta { name: "stethoscope", groups: "health", keywords: "doctor medical medicine nurse clinic hospital checkup" },
    IconMeta { name: "pill", groups: "health", keywords: "medicine medication drug pharmacy supplement vitamin" },
    IconMeta { name: "droplet", groups: "nature health", keywords: "water drop liquid rain drink hydration blood" },
    IconMeta { name: "sparkles", groups: "symbols art habits", keywords: "magic shine sparkle glitter clean beauty star special" },
    IconMeta { name: "wand", groups: "art media", keywords: "magic wizard spell fantasy trick" },
    IconMeta { name: "dice", groups: "media symbols", keywords: "game random chance luck roll boardgame" },
    IconMeta { name: "puzzle", groups: "media symbols", keywords: "game jigsaw piece solve problem logic" },
    IconMeta { name: "crown", groups: "symbols social", keywords: "king queen royal prize premium winner leader" },
    IconMeta { name: "gem", groups: "money symbols", keywords: "diamond jewel precious luxury value treasure" },
    IconMeta { name: "anchor", groups: "travel nature", keywords: "boat ship sea ocean sail nautical port" },
    IconMeta { name: "tent", groups: "travel nature", keywords: "camp camping outdoor hike festival" },
    IconMeta { name: "paw", groups: "nature", keywords: "pet dog cat animal puppy kitten vet" },
    IconMeta { name: "tree", groups: "nature", keywords: "forest plant nature wood park earth" },
    IconMeta { name: "sprout", groups: "nature home", keywords: "plant grow growth garden seed eco green" },
    IconMeta { name: "key", groups: "symbols tech home", keywords: "password unlock access login secure house" },
    IconMeta { name: "lock", groups: "symbols tech", keywords: "secure privacy password lock safety" },
    IconMeta { name: "swim", groups: "fitness", keywords: "swimming pool water sport sports exercise" },
    IconMeta { name: "basketball", groups: "fitness", keywords: "ball sport sports game hoop play" },
    IconMeta { name: "chess", groups: "media", keywords: "strategy board game piece logic" },
    IconMeta { name: "sword", groups: "media symbols", keywords: "war battle fight knight weapon rpg game" },
    IconMeta { name: "sunrise", groups: "weather nature", keywords: "morning dawn sun day start wake rise" },
    IconMeta { name: "rainbow", groups: "weather nature", keywords: "colors colours pride rain sky hope" },
    IconMeta { name: "library", groups: "study", keywords: "books read study school archive shelf" },
    IconMeta { name: "language", groups: "study", keywords: "translate translation world globe speak english" },
    IconMeta { name: "calculator", groups: "study money tech", keywords: "math calculate numbers accounting budget" },
    IconMeta { name: "shirt", groups: "home art", keywords: "clothes clothing fashion shop laundry wear" },
    IconMeta { name: "scissors", groups: "art home tech", keywords: "cut craft haircut trim snip barber" },
    IconMeta { name: "sun", groups: "weather nature", keywords: "day sunny summer light brightness morning" },
    IconMeta { name: "chart", groups: "work study", keywords: "analytics graph data stats statistics report progress" },
    IconMeta { name: "smile", groups: "social symbols", keywords: "happy face mood joy emotion feel good" },
    IconMeta { name: "trend", groups: "work study", keywords: "growth increase graph analytics progress improve" },
    IconMeta { name: "calendar", groups: "work", keywords: "date schedule event appointment month day time" },
    IconMeta { name: "star", groups: "symbols media", keywords: "favorite favourite rate rating best award wish" },
    IconMeta { name: "flame", groups: "nature habits fitness", keywords: "fire streak hot burn passion energy" },
    IconMeta { name: "pencil", groups: "study art", keywords: "edit write writing note draw sketch" },
    IconMeta { name: "command", groups: "tech", keywords: "keyboard shortcut cmd shell code operator" },
    IconMeta { name: "route", groups: "travel work", keywords: "path journey map directions itinerary trip" },
    IconMeta { name: "pin", groups: "work travel", keywords: "save location push important sticky keep" },
    IconMeta { name: "cloud", groups: "weather tech", keywords: "sky storage sync online weather" },
    IconMeta { name: "target", groups: "work fitness", keywords: "goal aim focus objective bullseye" },
    IconMeta { name: "compass", groups: "travel", keywords: "explore direction navigation map adventure" },
    IconMeta { name: "globe", groups: "travel social", keywords: "world earth language global internet country" },
    IconMeta { name: "camera", groups: "media tech", keywords: "photo photograph picture lens snapshot" },
    IconMeta { name: "gift", groups: "social money", keywords: "present reward birthday surprise party" },
    IconMeta { name: "gamepad", groups: "media", keywords: "gaming game controller play console video" },
    IconMeta { name: "film", groups: "media", keywords: "movie cinema video watch reel" },
    IconMeta { name: "coffee", groups: "food social", keywords: "drink cafe tea morning cup break" },
    IconMeta { name: "leaf", groups: "nature food", keywords: "plant eco green tea herb environment" },
    IconMeta { name: "code", groups: "tech", keywords: "developer program programming software web computer" },
    IconMeta { name: "pen", groups: "art study", keywords: "write writing draw ink fountain calligraphy" },
    IconMeta { name: "phone", groups: "tech social", keywords: "mobile cell call smartphone contact" },
    IconMeta { name: "tag", groups: "work symbols", keywords: "label price category keyword hashtag" },
    IconMeta { name: "note", groups: "study work", keywords: "document memo page write writing text" },
    IconMeta { name: "layers", groups: "tech symbols", keywords: "stack levels structure organize design" },
    IconMeta { name: "user", groups: "social", keywords: "person account profile individual human" },
    IconMeta { name: "clock", groups: "work weather", keywords: "time timer hours minutes schedule deadline" },
    IconMeta { name: "search", groups: "tech symbols", keywords: "find magnify look explore discover zoom" },
    IconMeta { name: "moon", groups: "weather nature", keywords: "night sleep evening dark lunar" },
    IconMeta { name: "trash", groups: "work symbols", keywords: "delete remove bin garbage waste rubbish" },
    IconMeta { name: "settings", groups: "tech symbols", keywords: "gear cog preferences config options tools" },
    IconMeta { name: "info", groups: "symbols tech", keywords: "information about help hint detail knowledge" },
    IconMeta { name: "alert", groups: "symbols work", keywords: "warning caution important danger error notice" },
];

fn is_subsequence(token: &str, word: &str) -> bool {
    let mut chars = word.chars();
    for ch in token.chars() {
        if !chars.any(|candidate| candidate == ch) {
            return false;
        }
    }
    true
}

fn within_one_edit(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let (mut i, mut j, mut edits) = (0usize, 0usize, 0usize);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        edits += 1;
        if edits > 1 {
            return false;
        }
        if a.len() > b.len() {
            i += 1;
        } else if a.len() < b.len() {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    if i < a.len() || j < b.len() {
        edits += 1;
    }
    edits <= 1
}

fn token_variants(token: &str) -> Vec<String> {
    let mut variants = vec![token.to_string()];
    if token.len() > 3 {
        if let Some(stem) = token.strip_suffix("ies") {
            variants.push(format!("{stem}y"));
        }
        if let Some(stem) = token.strip_suffix('s') {
            if !stem.is_empty() {
                variants.push(stem.to_string());
            }
        }
        if let Some(stem) = token.strip_suffix("ing") {
            if stem.len() >= 3 {
                variants.push(stem.to_string());
            }
        }
    }
    variants
}

fn token_in_text(token: &str, text: &str) -> bool {
    let variants = token_variants(token);
    variants.iter().any(|variant| text.contains(variant.as_str()))
}

fn token_matches(token: &str, meta: &IconMeta) -> bool {
    let hay = format!(
        "{} {} {}",
        meta.name.replace('-', " "),
        meta.groups,
        meta.keywords
    );
    let variants = token_variants(token);
    for variant in &variants {
        if hay.contains(variant.as_str()) {
            return true;
        }
    }
    for word in hay.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        for variant in &variants {
            let chars: Vec<char> = variant.chars().collect();
            if chars.len() >= 3
                && word.starts_with(chars[0])
                && is_subsequence(variant, word)
            {
                return true;
            }
            if chars.len() >= 4 && within_one_edit(variant, word) {
                return true;
            }
        }
    }
    false
}

/// Search category glyphs by name, group, synonym/keyword, plural, stem or a
/// near-enough fuzzy spelling. Every word in the query must match.
pub fn search_icons(query: &str, group: &str) -> Vec<&'static str> {
    let lower = query.to_lowercase();
    let tokens: Vec<String> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(|token| token.to_string())
        .collect();
    let raw = tokens.join(" ");
    let mut hits: Vec<(u8, &'static str)> = Vec::new();
    for meta in ICON_META {
        if !group.is_empty() && !meta.groups.split_whitespace().any(|g| g == group) {
            continue;
        }
        if !tokens.iter().all(|token| token_matches(token, meta)) {
            continue;
        }
        let name = meta.name.replace('-', " ");
        let score = if tokens.is_empty() {
            0
        } else if name == raw {
            0
        } else if name.starts_with(&raw) {
            1
        } else if tokens.iter().all(|token| token_in_text(token, &name)) {
            2
        } else {
            3
        };
        hits.push((score, meta.name));
    }
    hits.sort_by_key(|(score, _)| *score);
    hits.into_iter().map(|(_, name)| name).collect()
}

pub fn icon(name: &str, size: f32, color: Hsla) -> impl IntoElement {
    let svg = wrap(body(name));
    Icon::default()
        .data(svg.as_bytes())
        .w(px(size))
        .h(px(size))
        .text_color(color)
}

