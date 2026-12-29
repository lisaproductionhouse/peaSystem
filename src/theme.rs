use gpui::{Rgba, rgb};

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Rgba,
    pub surface: Rgba,
    pub chip: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub danger: Rgba,
}

impl Theme {
    pub fn new(dark: bool) -> Self {
        let pick = |light: u32, night: u32| rgb(if dark { night } else { light });
        Self {
            bg: pick(0xf4f6f9, 0x10141b),
            surface: pick(0xffffff, 0x181e27),
            chip: pick(0xeceff4, 0x222a35),
            border: pick(0xdce1e8, 0x2e3744),
            text: pick(0x1f2937, 0xe8ecf2),
            muted: pick(0x6b7280, 0x95a0af),
            accent: pick(0x23a447, 0x3cc15e),
            accent_soft: pick(0xedf9f0, 0x163021),
            danger: pick(0xd92d3a, 0xf25560),
        }
    }
}
