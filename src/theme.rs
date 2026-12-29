//! Bảng màu sáng và tối dùng chung.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use gpui::{Rgba, rgb};

static DARK: AtomicBool = AtomicBool::new(true);

pub fn is_dark() -> bool {
    DARK.load(Relaxed)
}

pub fn toggle() {
    DARK.fetch_xor(true, Relaxed);
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Rgba,
    pub surface: Rgba,
    pub selected: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub on_accent: Rgba,
    pub danger: Rgba,
}

pub fn theme() -> Theme {
    if is_dark() {
        Theme {
            bg: rgb(0x14171d),
            surface: rgb(0x1d222b),
            selected: rgb(0x3b3120),
            border: rgb(0x2e3542),
            text: rgb(0xe9edf2),
            muted: rgb(0x919bab),
            accent: rgb(0xf0aa3c),
            on_accent: rgb(0x17130a),
            danger: rgb(0xe8705f),
        }
    } else {
        Theme {
            bg: rgb(0xf4f6f9),
            surface: rgb(0xffffff),
            selected: rgb(0xffedc7),
            border: rgb(0xd5dae3),
            text: rgb(0x1a1f29),
            muted: rgb(0x596273),
            accent: rgb(0x9a5f00),
            on_accent: rgb(0xffffff),
            danger: rgb(0xb8392a),
        }
    }
}
