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
    pub control: Rgba,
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
            bg: rgb(0x1f2120),
            surface: rgb(0x292c2a),
            control: rgb(0x343835),
            selected: rgb(0x34462a),
            border: rgb(0x3d423e),
            text: rgb(0xf3f5f2),
            muted: rgb(0xa5aca4),
            accent: rgb(0x92d35c),
            on_accent: rgb(0x142208),
            danger: rgb(0xff8a7a),
        }
    } else {
        Theme {
            bg: rgb(0xf3f4f2),
            surface: rgb(0xffffff),
            control: rgb(0xeef0ec),
            selected: rgb(0xe3f2d5),
            border: rgb(0xe1e5de),
            text: rgb(0x1b1e1a),
            muted: rgb(0x5c6358),
            accent: rgb(0x3d7a14),
            on_accent: rgb(0xffffff),
            danger: rgb(0xc42b1c),
        }
    }
}
