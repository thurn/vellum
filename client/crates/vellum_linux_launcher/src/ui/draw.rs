//! Paint directly into softbuffer's RGB pixels. The installer runs before the
//! game's fonts, textures or graphics drivers are available.

use std::io::Cursor;

use ab_glyph::{Font, FontRef, ScaleFont, VariableFont, point};
use kit_base::tokens::{color, type_style};
use winit::window::Icon;

use super::screen::{Action, FIELD, HEIGHT, Location, Rect, Screen, Status, WIDTH};
use crate::preflight::Missing;

mod amethyst;
use amethyst::Face;

const fn rgb([r, g, b, _]: [u8; 4]) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

const TEXT: u32 = rgb(color::TEXT);
const LAVENDER: u32 = rgb(color::HEADING);
const RED: u32 = 0x00ff_ab95;

pub struct Assets {
    font: FontRef<'static>,
    title: FontRef<'static>,
    section: FontRef<'static>,
    action: FontRef<'static>,
    icon: Vec<u8>,
}

fn icon_pixels() -> Vec<u8> {
    let png = include_bytes!("../../icon.png");
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
    let mut rgba = vec![0; 256 * 256 * 4];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!(
        (info.width, info.height, info.color_type),
        (256, 256, png::ColorType::Rgba)
    );
    rgba
}

/// The game window uses the same artwork as the installer and the desktop entry.
pub fn window_icon() -> Icon {
    Icon::from_rgba(icon_pixels(), 256, 256).unwrap()
}

impl Assets {
    pub fn new() -> Self {
        let font = FontRef::try_from_slice(include_bytes!("../../../kit_base/fonts/OpenSans.ttf"))
            .unwrap();
        // Only embed the three faces the installer needs. The full client
        // font registry also includes card text and symbols.
        let mut title =
            FontRef::try_from_slice(include_bytes!("../../../kit_base/fonts/Cinzel.ttf")).unwrap();
        let mut section = title.clone();
        let mut action =
            FontRef::try_from_slice(include_bytes!("../../../kit_base/fonts/CrimsonPro.ttf"))
                .unwrap();
        title.set_variation(b"wght", f32::from(type_style::SETTINGS_TITLE.weight));
        section.set_variation(b"wght", f32::from(type_style::SECTION.weight));
        action.set_variation(b"wght", f32::from(type_style::ACTION.weight));
        Self {
            font,
            title,
            section,
            action,
            icon: icon_pixels(),
        }
    }

    // Measure from the caret in both directions so very long paths cost only
    // the number of glyphs that fit. Clicks use the same visible range.
    fn visible(&self, loc: &Location) -> std::ops::Range<usize> {
        let font = self.font.as_scaled(19.0);
        let mut width = 0.0;
        let mut range = loc.cursor..loc.cursor;
        for (i, c) in loc.text[..loc.cursor].char_indices().rev() {
            let advance = font.h_advance(font.glyph_id(c));
            if width + advance > FIELD.2 as f32 - 34.0 {
                break;
            }
            width += advance;
            range.start = i;
        }
        for c in loc.text[loc.cursor..].chars() {
            width += font.h_advance(font.glyph_id(c));
            if width > FIELD.2 as f32 - 30.0 {
                break;
            }
            range.end += c.len_utf8();
        }
        range
    }

    pub fn place_cursor(&self, loc: &mut Location, x: u32) {
        let font = self.font.as_scaled(19.0);
        let range = self.visible(loc);
        let mut pen = 46.0;
        loc.selected = false;
        loc.cursor = range.start;
        for c in loc.text[range].chars() {
            let advance = font.h_advance(font.glyph_id(c));
            if (x as f32) < pen + advance / 2.0 {
                break;
            }
            loc.cursor += c.len_utf8();
            pen += advance;
        }
    }

    pub fn icon(&self) -> Icon {
        Icon::from_rgba(self.icon.clone(), 256, 256).unwrap()
    }
}

pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    stride: usize,
    scale: f32,
    assets: &'a Assets,
}

fn blend(bg: u32, fg: u32, a: u8) -> u32 {
    // Map 0..=255 to 0..=256 so a transparent shadow never darkens the panel.
    let a = u32::from(a) + u32::from(a >> 7);
    let b = 256 - a;
    let rb = ((bg & 0x00ff_00ff) * b + (fg & 0x00ff_00ff) * a + 0x0080_0080) >> 8;
    let g = ((bg & 0xff00) * b + (fg & 0xff00) * a + 0x8000) >> 8;
    (rb & 0x00ff_00ff) | (g & 0xff00)
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], width: u32, height: u32, assets: &'a Assets) -> Self {
        let scale = (width as f32 / WIDTH as f32).min(height as f32 / HEIGHT as f32);
        Self {
            pixels,
            stride: width as usize,
            scale,
            assets,
        }
    }

    fn px(&self, n: u32) -> usize {
        (n as f32 * self.scale).round() as usize
    }

    fn width(&self, text: &str, size: u32) -> f32 {
        Self::measure(&self.assets.font, text, size)
    }

    fn measure(face: &FontRef<'_>, text: &str, size: u32) -> f32 {
        let font = face.as_scaled(size as f32);
        text.chars().map(|c| font.h_advance(font.glyph_id(c))).sum()
    }

    fn text(&mut self, x: u32, y: u32, size: u32, color: u32, text: &str) {
        self.label(&self.assets.font, x, y, size, color, text);
    }

    fn label(&mut self, face: &FontRef<'_>, x: u32, y: u32, size: u32, color: u32, text: &str) {
        let font = face.as_scaled(size as f32 * self.scale);
        let mut pen = point(self.px(x) as f32, self.px(y) as f32 + font.ascent());
        for c in text.chars() {
            let mut glyph = font.scaled_glyph(c);
            glyph.position = pen;
            pen.x += font.h_advance(glyph.id);
            if let Some(outline) = font.outline_glyph(glyph) {
                let bounds = outline.px_bounds();
                outline.draw(|x, y, coverage| {
                    let x = bounds.min.x as i32 + x as i32;
                    let y = bounds.min.y as i32 + y as i32;
                    if x >= 0
                        && x < self.stride as i32
                        && y >= 0
                        && let Some(p) = self.pixels.get_mut(y as usize * self.stride + x as usize)
                    {
                        *p = blend(*p, color, (coverage * 255.0) as u8);
                    }
                });
            }
        }
    }

    fn lines(&mut self, mut y: u32, size: u32, color: u32, text: &str, limit: usize) {
        let mut rest = text.trim();
        for row in 0..limit {
            let mut end = rest.len();
            let mut space = 0;
            let mut width = 0.0;
            for (i, c) in rest.char_indices() {
                if c.is_whitespace() {
                    space = i;
                }
                width += self.width(&rest[i..i + c.len_utf8()], size);
                if width > 446.0 || c == '\n' {
                    end = if space > 0 { space } else { i };
                    break;
                }
            }
            if row + 1 == limit && end < rest.len() {
                self.text(32, y, size, color, &format!("{}…", &rest[..end]));
            } else {
                self.text(32, y, size, color, &rest[..end]);
            }
            rest = rest[end..].trim_start();
            if rest.is_empty() {
                break;
            }
            y += size + 3;
        }
    }

    fn section(&mut self, y: u32, text: &str) {
        let face = &self.assets.section;
        let size = type_style::SECTION.size as u32;
        self.label(face, 32, y, size, LAVENDER, text);
        self.section_rule(
            46 + Self::measure(face, text, size).round() as u32,
            y + size / 2,
        );
    }

    fn header(&mut self, title: &str) {
        self.panel();
        let size = self.px(54);
        for y in 0..size {
            for x in 0..size {
                let i = ((y * 256 / size) * 256 + x * 256 / size) * 4;
                let c = &self.assets.icon[i..i + 4];
                let rgb = u32::from_be_bytes([0, c[0], c[1], c[2]]);
                let index = (self.px(20) + y) * self.stride + self.px(32) + x;
                self.pixels[index] = blend(self.pixels[index], rgb, c[3]);
            }
        }
        let face = &self.assets.title;
        let size = 39;
        let x = (WIDTH - Self::measure(face, title, size).round() as u32) / 2;
        self.label(face, x, 28, size, rgb(color::SECONDARY), title);
        self.label(face, x, 27, size, TEXT, title);
    }

    pub fn paint(
        &mut self,
        screen: &Screen,
        hover: Option<(Action, u32)>,
        notice: &str,
        bar: f32,
        phase: f32,
    ) {
        match screen {
            Screen::Welcome(loc) => {
                self.header("Install Vellum");
                self.section(120, "Install location");
                self.control(FIELD, Face::Field, None);
                let range = self.assets.visible(loc);
                let prefix = &loc.text[range.start..loc.cursor];
                let visible = &loc.text[range];
                if loc.selected {
                    self.rect(
                        Rect(46, 171, self.width(visible, 19) as u32, 26),
                        2,
                        rgb(color::PRIMARY),
                    );
                }
                self.text(46, 174, 19, TEXT, visible);
                self.rect(
                    Rect(46 + self.width(prefix, 19).round() as u32, 173, 1, 22),
                    0,
                    LAVENDER,
                );
                match &loc.status {
                    Ok((_, kib)) => self.text(
                        32,
                        218,
                        17,
                        blend(TEXT, rgb(color::SILVER), 100),
                        &format!(
                            "Writable    •    {:.1} GiB free    •    250 MiB required",
                            *kib as f64 / 1_048_576.0
                        ),
                    ),
                    Err(why) => self.lines(218, 17, RED, why, 3),
                }
            }
            Screen::Warning {
                report, package, ..
            } => {
                self.header("Missing libraries");
                let names: Vec<_> = report
                    .missing
                    .iter()
                    .map(|m| match m {
                        Missing::Devices => "libudev.so.1",
                        Missing::Audio => "libasound.so.2",
                        Missing::Graphics => "libvulkan.so.1 or libGL.so.1",
                    })
                    .collect();
                self.text(32, 108, 16, RED, &names.join("  •  "));
                self.lines(193, 16, TEXT, &report.commands()[*package], 4);
            }
            Screen::Download(progress) => {
                let status = Status::from(progress);
                self.header("Setting up Vellum");
                self.section(120, status.stage);
                self.text(32, 162, 23, TEXT, &status.text);
                self.rect(Rect(32, 212, 456, 10), 5, rgb(color::SECONDARY));
                let (x, w) = if status.fraction.is_some() {
                    (32, (456.0 * bar) as u32)
                } else {
                    (32 + (352.0 * phase) as u32, 104)
                };
                self.rect(Rect(x, 212, w, 10), 5, rgb(color::GLOW));
            }
            Screen::Error(why) => {
                self.header("Installation failed");
                self.lines(120, 18, RED, why, 7);
            }
            Screen::Done | Screen::Cancelled => return,
        }
        self.buttons(screen, hover);
        self.text(32, 299, 17, LAVENDER, notice);
    }

    fn buttons(&mut self, screen: &Screen, hover: Option<(Action, u32)>) {
        for (action, rect) in screen.buttons() {
            let selected = matches!(screen, Screen::Warning { package, .. } if action == Action::Package(*package));
            let primary = selected || matches!(action, Action::Install | Action::Proceed);
            let disabled = matches!(screen, Screen::Welcome(loc) if loc.status.is_err())
                && action == Action::Install;
            let label = if matches!(screen, Screen::Error(_)) && action == Action::Close {
                "Close"
            } else {
                action.label()
            };
            let face = if disabled {
                Face::Disabled
            } else if primary {
                Face::Primary
            } else {
                Face::Secondary
            };
            let light = hover
                .filter(|(target, _)| *target == action && !disabled)
                .map(|(_, x)| x);
            self.control(rect, face, light);
            let size = if rect.3 == 32 {
                19
            } else {
                type_style::ACTION.size as u32
            };
            let font = &self.assets.action;
            let x = rect.0 + (rect.2 - Self::measure(font, label, size).round() as u32) / 2;
            let y = rect.1 + (rect.3 - size) / 2;
            self.label(font, x, y + 1, size, rgb(color::SECONDARY), label);
            self.label(
                font,
                x,
                y,
                size,
                if disabled {
                    rgb(color::DISABLED_INK)
                } else {
                    TEXT
                },
                label,
            );
        }
    }
}
