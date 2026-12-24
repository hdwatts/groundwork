//! Colours, type and depth, taken from the approved mockup (`design/page/style.css`).

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
use std::borrow::Cow;

pub const INK: u32 = 0xf0f1f4ff;
pub const SOFT: u32 = 0xa4a8b3ff;
pub const DIM: u32 = 0x7f8490ff;
pub const LINE: u32 = 0xffffff17;
pub const BLUE: u32 = 0x5e9effff;
pub const YOU: u32 = 0xa9caffff;
pub const GREEN: u32 = 0x62c974ff;
pub const PINK: u32 = 0xff5c9bff;
pub const YELLOW: u32 = 0xeebd5aff;
pub const RED: u32 = 0xf2756bff;
pub const GREY: u32 = 0x5c616cff;

/// Behind the content, opaque.
pub const FLOOR: u32 = 0x17191dff;
pub const CARD: u32 = 0x1b1d21ff;
pub const BAR: u32 = 0x26292fff;
/// Over the blurred desktop.
pub const SIDE: u32 = 0x2b2e35b8;
pub const PANEL: u32 = 0x22252aff;
pub const FLOAT: u32 = 0x33363eff;

pub const ADDED: u32 = 0x62c97426;
pub const REMOVED: u32 = 0xf2756b26;

pub fn c(hex: u32) -> Hsla {
    rgba(hex).into()
}

pub fn down(from: u32, to: u32) -> Background {
    linear_gradient(
        180.,
        linear_color_stop(c(from), 0.),
        linear_color_stop(c(to), 1.),
    )
}

pub fn drop_shadow(y: f32, blur: f32, color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), c(color)).blur_radius(px(blur))
}

/// The light line along the top edge of raised things.
pub fn top_light(color: u32) -> BoxShadow {
    BoxShadow::new(px(0.), px(1.), c(color)).inset()
}

pub const WEIGHT_MEDIUM: FontWeight = FontWeight(550.);
pub const WEIGHT_STRONG: FontWeight = FontWeight(620.);

const MONO_FILE: &str = "/System/Library/Fonts/SFNSMono.ttf";

pub struct Fonts {
    pub mono: SharedString,
}

impl Global for Fonts {}

pub fn mono(cx: &App) -> SharedString {
    cx.try_global::<Fonts>()
        .map_or("Menlo".into(), |f| f.mono.clone())
}

/// SF Mono ships with macOS but is not offered to apps by name, so it is read from disk.
fn load_mono(cx: &App) -> SharedString {
    let before = cx.text_system().all_font_names();
    if let Ok(bytes) = std::fs::read(MONO_FILE)
        && cx.text_system().add_fonts(vec![Cow::Owned(bytes)]).is_ok()
    {
        let names = cx.text_system().all_font_names();
        if let Some(name) = names.iter().find(|n| {
            let l = n.to_lowercase();
            l.contains("mono") && l.contains("sf") && (!before.contains(n) || n.starts_with('.'))
        }) {
            return name.clone().into();
        }
    }
    "Menlo".into()
}

pub fn install(cx: &mut App) {
    let mono = load_mono(cx);
    cx.set_global(Fonts { mono: mono.clone() });
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |t| {
        t.font_family = ".SystemUIFont".into();
        t.mono_font_family = mono;
        t.radius = px(9.);
        t.radius_lg = px(14.);
        let k = &mut t.colors;
        k.background = c(FLOOR);
        k.foreground = c(INK);
        k.muted_foreground = c(DIM);
        k.border = c(LINE);
        k.input = c(0xffffff1a);
        k.ring = c(BLUE);
        k.caret = c(BLUE);
        k.selection = c(0x5e9eff55);
        k.primary = c(0x4c8ef7ff);
        k.popover = c(FLOAT);
        k.popover_foreground = c(INK);
        k.title_bar_border = c(0x00000077);
        k.scrollbar = c(0x00000000);
        k.scrollbar_thumb = c(0xffffff38);
        k.scrollbar_thumb_hover = c(0xffffff59);
        // The editor's text sits on the floor, so its line numbers do too.
        let mut code = (*t.highlight_theme).clone();
        code.style.editor_background = Some(c(FLOOR));
        code.style.editor_gutter_background = Some(c(FLOOR));
        t.highlight_theme = std::sync::Arc::new(code);
    });
}
