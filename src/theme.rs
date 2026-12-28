use gpui::{Rgba, rgb};

/// Bảng màu dùng chung; thêm theme sáng sau này chỉ cần sửa ở đây.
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
}
