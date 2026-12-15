//! Every typeface ships inside the binary, so the app stays portable.

use gpui_kit::*;
use std::borrow::Cow;

static FONTS: [&[u8]; 21] = [
    include_bytes!("../assets/fonts/Bricolage-Regular.ttf"),
    include_bytes!("../assets/fonts/Bricolage-Medium.ttf"),
    include_bytes!("../assets/fonts/Bricolage-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Bricolage-Bold.ttf"),
    include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"),
    include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"),
    include_bytes!("../assets/fonts/DMMono-Regular.ttf"),
    include_bytes!("../assets/fonts/DMMono-Medium.ttf"),
    include_bytes!("../assets/fonts/Cormorant-Light.ttf"),
    include_bytes!("../assets/fonts/Cormorant-LightItalic.ttf"),
    include_bytes!("../assets/fonts/Cormorant-Regular.ttf"),
    include_bytes!("../assets/fonts/Cormorant-Italic.ttf"),
    include_bytes!("../assets/fonts/Cormorant-Medium.ttf"),
    include_bytes!("../assets/fonts/Cormorant-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Outfit-Light.ttf"),
    include_bytes!("../assets/fonts/Outfit-Regular.ttf"),
    include_bytes!("../assets/fonts/Outfit-Medium.ttf"),
    include_bytes!("../assets/fonts/Outfit-SemiBold.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf"),
    include_bytes!("../assets/fonts/FiraCodeNerdFont-Regular.ttf"),
];

pub(crate) fn load(cx: &mut App) {
    let bundle: Vec<Cow<'static, [u8]>> = FONTS
        .iter()
        .map(|bytes| Cow::Borrowed(*bytes))
        .collect();
    cx.text_system().add_fonts(bundle).expect("lattice: fonts");
}
