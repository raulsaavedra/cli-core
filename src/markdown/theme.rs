use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub prose: Color,
    pub strong: Color,
    pub heading: Color,
    pub subheading: Color,
    pub minor: Color,
    pub code: Color,
    pub link: Color,
    pub quote: Color,
    pub faint: Color,
    pub border: Color,
}

impl Default for Theme {
    fn default() -> Theme {
        Theme {
            prose: Color::Rgb(0xD6, 0xDE, 0xEB),
            strong: Color::Rgb(0xAD, 0xDB, 0x67),
            heading: Color::Rgb(0xFF, 0xCB, 0x6B),
            subheading: Color::Rgb(0x7F, 0xDB, 0xCA),
            minor: Color::Rgb(0xFF, 0xFF, 0xFF),
            code: Color::Rgb(0xAF, 0xD7, 0xFF),
            link: Color::Rgb(0xAF, 0xD7, 0xFF),
            quote: Color::Rgb(0x9A, 0xA7, 0xBB),
            faint: Color::Rgb(0x56, 0x68, 0x8A),
            border: Color::Rgb(0x2F, 0x44, 0x69),
        }
    }
}
