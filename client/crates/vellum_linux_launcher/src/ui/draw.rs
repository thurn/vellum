//! Paint directly into softbuffer's RGB pixels. The installer runs before the
//! game's fonts, textures or graphics drivers are available.

use std::io::Cursor;

use ab_glyph::{Font, FontRef, ScaleFont, point};
use winit::window::Icon;

use super::screen::{Action, FIELD, HEIGHT, Location, Rect, Screen, Status, WIDTH};
use crate::preflight::Missing;

const PAPER: u32 = 0x00ff_f4da;
const MUTED: u32 = 0x00b6_bfd2;
const GOLD: u32 = 0x00f2_c986;
const INK: u32 = 0x0010_141e;
const PANEL: u32 = 0x0022_2c40;
const GREEN: u32 = 0x0083_d8ba;
const RED: u32 = 0x00ff_ab95;

pub struct Assets {
    font: FontRef<'static>,
    icon: Vec<u8>,
}

impl Assets {
    pub fn new() -> Self {
        let font = FontRef::try_from_slice(include_bytes!("../../../kit_base/fonts/OpenSans.ttf"))
            .unwrap();
        // The app icon's ic09 entry is a 512 px RGBA PNG. Average each 2x2 block
        // as the Linux package builder does for the desktop's 256 px icon.
        let icns = include_bytes!("../../../vellum_client/macos/icon.icns");
        let mut reader = png::Decoder::new(Cursor::new(&icns[16..]))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; 512 * 512 * 4];
        let info = reader.next_frame(&mut rgba).unwrap();
        assert_eq!(
            (info.width, info.height, info.color_type),
            (512, 512, png::ColorType::Rgba)
        );
        let mut icon = Vec::with_capacity(256 * 256 * 4);
        for y in 0..256 {
            for x in 0..256 {
                for c in 0..4 {
                    let i = (y * 512 + x) * 8 + c;
                    let sum: u32 = [0, 4, 2048, 2052]
                        .iter()
                        .map(|offset| u32::from(rgba[i + offset]))
                        .sum();
                    icon.push((sum / 4) as u8);
                }
            }
        }
        Self { font, icon }
    }

    // Measure from the caret in both directions so very long paths cost only
    // the number of glyphs that fit. Clicks use the same visible range.
    fn visible(&self, loc: &Location) -> std::ops::Range<usize> {
        let font = self.font.as_scaled(19.0);
        let mut width = 0.0;
        let mut range = loc.cursor..loc.cursor;
        for (i, c) in loc.text[..loc.cursor].char_indices().rev() {
            let advance = font.h_advance(font.glyph_id(c));
            if width + advance > 422.0 {
                break;
            }
            width += advance;
            range.start = i;
        }
        for c in loc.text[loc.cursor..].chars() {
            width += font.h_advance(font.glyph_id(c));
            if width > 426.0 {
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

fn blend(bg: u32, fg: u32, a: u32) -> u32 {
    let b = 255 - a;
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

    fn rect(&mut self, Rect(x, y, w, h): Rect, radius: u32, color: u32) {
        let r = self.px(radius.min(w / 2).min(h / 2));
        let (left, right, top, bottom) = (self.px(x), self.px(x + w), self.px(y), self.px(y + h));
        for row in top..bottom {
            let dy = r.saturating_sub((row - top).min(bottom - row - 1));
            let pad = r - (r * r - dy * dy).isqrt();
            let start = row * self.stride;
            if left + 2 * pad < right {
                self.pixels[start + left + pad..start + right - pad].fill(color);
            }
        }
    }

    fn width(&self, text: &str, size: u32) -> f32 {
        let font = self.assets.font.as_scaled(size as f32);
        text.chars().map(|c| font.h_advance(font.glyph_id(c))).sum()
    }

    fn text(&mut self, x: u32, y: u32, size: u32, color: u32, text: &str) {
        let font = self.assets.font.as_scaled(size as f32 * self.scale);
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
                        *p = blend(*p, color, (coverage * 255.0) as u32);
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

    fn header(&mut self, title: &str) {
        self.pixels.fill(INK);
        self.rect(Rect(0, 0, 520, 94), 0, 0x0019_2133);
        self.rect(Rect(0, 94, 520, 1), 0, 0x0036_4159);
        let size = self.px(64);
        for y in 0..size {
            for x in 0..size {
                let i = ((y * 256 / size) * 256 + x * 256 / size) * 4;
                let c = &self.assets.icon[i..i + 4];
                let rgb = u32::from_be_bytes([0, c[0], c[1], c[2]]);
                let index = (self.px(15) + y) * self.stride + self.px(24) + x;
                self.pixels[index] = blend(self.pixels[index], rgb, u32::from(c[3]));
            }
        }
        self.text(102, 19, 18, GOLD, "V E L L U M");
        self.text(101, 41, 30, PAPER, title);
    }

    pub fn paint(
        &mut self,
        screen: &Screen,
        hover: Option<Action>,
        notice: &str,
        bar: f32,
        phase: f32,
    ) {
        match screen {
            Screen::Welcome(loc) => {
                self.header("Install Vellum");
                self.text(32, 126, 21, PAPER, "Install location");
                self.rect(FIELD, 8, GOLD);
                self.rect(Rect(33, 163, 454, 42), 7, PANEL);
                let range = self.assets.visible(loc);
                let prefix = &loc.text[range.start..loc.cursor];
                let visible = &loc.text[range];
                if loc.selected {
                    self.rect(
                        Rect(46, 171, self.width(visible, 19) as u32, 26),
                        2,
                        0x0042_5a82,
                    );
                }
                self.text(46, 174, 19, PAPER, visible);
                self.rect(
                    Rect(46 + self.width(prefix, 19).round() as u32, 173, 1, 22),
                    0,
                    GOLD,
                );
                match &loc.status {
                    Ok((_, kib)) => self.text(
                        32,
                        218,
                        17,
                        GREEN,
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
                self.lines(193, 16, PAPER, &report.commands()[*package], 4);
            }
            Screen::Download(progress) => {
                let status = Status::from(progress);
                self.header("Setting up Vellum");
                self.text(32, 130, 18, MUTED, status.stage);
                self.text(32, 162, 23, PAPER, &status.text);
                self.rect(Rect(32, 212, 456, 10), 5, PANEL);
                let (x, w) = if status.fraction.is_some() {
                    (32, (456.0 * bar) as u32)
                } else {
                    (32 + (352.0 * phase) as u32, 104)
                };
                self.rect(Rect(x, 212, w, 10), 5, GOLD);
            }
            Screen::Error(why) => {
                self.header("Installation failed");
                self.lines(120, 18, RED, why, 7);
            }
            Screen::Done | Screen::Cancelled => return,
        }
        self.buttons(screen, hover);
        self.text(32, 299, 17, MUTED, notice);
    }

    fn buttons(&mut self, screen: &Screen, hover: Option<Action>) {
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
            let (bg, fg) = if disabled {
                (PANEL, 0x0089_94a9)
            } else if primary {
                (GOLD, INK)
            } else {
                (PANEL, PAPER)
            };
            self.rect(
                rect,
                7,
                if hover == Some(action) && !disabled {
                    blend(bg, 0x00ff_ffff, 35)
                } else {
                    bg
                },
            );
            let size = if rect.3 == 32 { 16 } else { 19 };
            self.text(
                rect.0 + (rect.2 - self.width(label, size) as u32) / 2,
                rect.1 + (rect.3 - size) / 2,
                size,
                fg,
                label,
            );
        }
    }
}
