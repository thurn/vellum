//! Software drawing for the installer window, which opens before any graphics driver is known to
//! work. Distances are logical points; a [`Canvas`] multiplies them by the display's scale.

use ab_glyph::{Font, FontRef, ScaleFont, point};

/// A rectangle in logical points: left, top, width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);

impl Rect {
    pub fn contains(self, (x, y): (f32, f32)) -> bool {
        (self.0..self.0 + self.2).contains(&x) && (self.1..self.1 + self.3).contains(&y)
    }

    /// How far a point is outside this rectangle with corners of `radius`. Negative inside.
    pub fn distance(self, radius: f32, x: f32, y: f32) -> f32 {
        let dx = (x - self.0 - self.2 / 2.0).abs() - self.2 / 2.0 + radius;
        let dy = (y - self.1 - self.3 / 2.0).abs() - self.3 / 2.0 + radius;
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
    }
}

/// Mixes two packed pixels channel by channel, `t` running from 0 (all `a`) to 256 (all `b`).
fn lerp(a: u32, b: u32, t: u32) -> u32 {
    const LOW: u32 = 0x00ff_00ff;
    let s = 256 - t;
    let even = ((a & LOW) * s + (b & LOW) * t) >> 8;
    let odd = ((a >> 8) & LOW) * s + ((b >> 8) & LOW) * t;
    (even & LOW) | (odd & !LOW)
}

/// Paints `color` over `under` with `alpha` from 0 to 1.
pub fn mix(under: u32, color: u32, alpha: f32) -> u32 {
    lerp(under, color, (alpha.clamp(0.0, 1.0) * 256.0) as u32)
}

/// A picture drawn once at the display's scale, as premultiplied `0xAARRGGBB` pixels. Its
/// outermost pixels are transparent, so that a rotated copy has smooth edges.
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

/// Where and how a [`Sprite`] is drawn.
#[derive(Clone, Copy)]
pub struct Pose {
    /// The center, in logical points.
    pub x: f32,
    pub y: f32,
    /// Clockwise, in radians.
    pub turn: f32,
    pub size: f32,
    pub opacity: f32,
    /// How bright the picture is, from 0 to 1.
    pub light: f32,
    /// Where a diagonal highlight crosses the picture, as a share of its width.
    pub glint: Option<f32>,
}

/// One frame of the window, in the `0x00RRGGBB` pixels softbuffer presents.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub width: usize,
    pub height: usize,
    pub scale: f32,
}

impl Canvas<'_> {
    /// Calls `paint` with the logical center and the color of each pixel in `area`.
    pub fn shade(&mut self, area: Rect, paint: impl Fn(f32, f32, u32) -> u32) {
        let clip = |edge: f32, limit: usize| ((edge * self.scale).max(0.0) as usize).min(limit);
        let (left, right) = (
            clip(area.0, self.width),
            clip(area.0 + area.2 + 1.0, self.width),
        );
        for row in clip(area.1, self.height)..clip(area.1 + area.3 + 1.0, self.height) {
            let y = (row as f32 + 0.5) / self.scale;
            for column in left..right {
                let pixel = &mut self.pixels[row * self.width + column];
                *pixel = paint((column as f32 + 0.5) / self.scale, y, *pixel);
            }
        }
    }

    /// Fills a rounded rectangle, taking the color at each point from `color`.
    pub fn fill(&mut self, rect: Rect, radius: f32, alpha: f32, color: impl Fn(f32, f32) -> u32) {
        let scale = self.scale;
        self.shade(rect, |x, y, under| {
            let inside = (0.5 - rect.distance(radius, x, y) * scale).clamp(0.0, 1.0);
            mix(under, color(x, y), inside * alpha)
        });
    }

    /// A soft round light of `radius` at `(x, y)`.
    pub fn glow(&mut self, x: f32, y: f32, radius: f32, color: u32, alpha: f32) {
        let area = Rect(x - radius, y - radius, 2.0 * radius, 2.0 * radius);
        self.shade(area, |u, v, under| {
            let fade = (1.0 - (u - x).hypot(v - y) / radius).max(0.0);
            mix(under, color, alpha * fade * fade)
        });
    }

    /// Draws `sprite`, sampling between its pixels so that it moves and turns smoothly.
    pub fn draw(&mut self, sprite: &Sprite, pose: Pose) {
        let (sin, cos) = pose.turn.sin_cos();
        let (w, h) = (sprite.width as f32, sprite.height as f32);
        let (cx, cy) = (pose.x * self.scale, pose.y * self.scale);
        let reach_x = (w * cos.abs() + h * sin.abs()) * pose.size / 2.0;
        let reach_y = (w * sin.abs() + h * cos.abs()) * pose.size / 2.0;
        let clip = |edge: f32, limit: usize| (edge.max(0.0) as usize).min(limit);
        let columns = clip(cx - reach_x, self.width)..clip(cx + reach_x + 1.0, self.width);
        let opacity = (pose.opacity.clamp(0.0, 1.0) * 256.0) as u32;
        let light = (pose.light.clamp(0.0, 1.0) * 256.0) as u32;
        for row in clip(cy - reach_y, self.height)..clip(cy + reach_y + 1.0, self.height) {
            let dy = (row as f32 + 0.5 - cy) / pose.size;
            for column in columns.clone() {
                let dx = (column as f32 + 0.5 - cx) / pose.size;
                let u = dx * cos + dy * sin + w / 2.0 - 0.5;
                let v = dy * cos - dx * sin + h / 2.0 - 0.5;
                if u < 0.0 || v < 0.0 || u >= w - 1.0 || v >= h - 1.0 {
                    continue;
                }
                let at = v as usize * sprite.width + u as usize;
                let (fu, fv) = ((u.fract() * 256.0) as u32, (v.fract() * 256.0) as u32);
                let (top, bottom) = (
                    &sprite.pixels[at..at + 2],
                    &sprite.pixels[at + sprite.width..at + sprite.width + 2],
                );
                let mut source = lerp(lerp(top[0], top[1], fu), lerp(bottom[0], bottom[1], fu), fv);
                let alpha = source >> 24;
                if alpha == 0 {
                    continue;
                }
                source = lerp(alpha << 24, source, light);
                if let Some(glint) = pose.glint
                    && alpha == 255
                {
                    let off = (u / w + 0.35 * v / h - glint).abs();
                    source = mix(source, 0xffff_ffff, 0.3 * (1.0 - off * 6.0).max(0.0));
                }
                source = lerp(0, source, opacity);
                let under = &mut self.pixels[row * self.width + column];
                *under = source.wrapping_add(lerp(*under, 0, (source >> 24) + (source >> 31)))
                    & 0x00ff_ffff;
            }
        }
    }

    /// Draws one line with its baseline at `y`. `anchor` is the share of the text's width that
    /// lies left of `x`: 0 starts the text there, 0.5 centers it and 1 ends it there.
    pub fn text(&mut self, line: &Line<'_>, x: f32, y: f32, anchor: f32, text: &str) {
        let font = line.font.as_scaled(line.size * self.scale);
        let start = (x - line.width(text) * anchor) * self.scale;
        let mut pen = point(start, (y * self.scale).round());
        for c in text.chars() {
            let mut glyph = font.scaled_glyph(c);
            glyph.position = pen;
            pen.x += font.h_advance(glyph.id) + line.spacing * self.scale;
            let Some(outline) = font.outline_glyph(glyph) else {
                continue;
            };
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, coverage| {
                let (px, py) = (bounds.min.x + gx as f32, bounds.min.y + gy as f32);
                if px >= 0.0
                    && py >= 0.0
                    && (px as usize) < self.width
                    && (py as usize) < self.height
                {
                    let pixel = &mut self.pixels[py as usize * self.width + px as usize];
                    *pixel = mix(*pixel, line.color, coverage * line.alpha);
                }
            });
        }
    }
}

/// How a line of text looks.
pub struct Line<'a> {
    pub font: &'a FontRef<'static>,
    /// The font size and the extra space after each letter, in logical points.
    pub size: f32,
    pub spacing: f32,
    pub color: u32,
    pub alpha: f32,
}

impl Line<'_> {
    pub fn width(&self, text: &str) -> f32 {
        let font = self.font.as_scaled(self.size);
        text.chars()
            .map(|c| font.h_advance(font.glyph_id(c)) + self.spacing)
            .sum::<f32>()
            - self.spacing
    }

    /// `text`, or as much of it as fits in `width` followed by an ellipsis.
    pub fn shorten(&self, text: &str, width: f32) -> String {
        if self.width(text) <= width {
            return text.to_owned();
        }
        let mut short = text.to_owned();
        while short.pop().is_some() {
            let candidate = format!("{}…", short.trim_end());
            if self.width(&candidate) <= width {
                return candidate;
            }
        }
        short
    }
}
