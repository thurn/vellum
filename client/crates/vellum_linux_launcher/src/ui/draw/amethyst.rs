//! Software equivalents of the Amethyst panel, divider and controls. All
//! distances are in logical points, including the falloff outside a button.

use kit_base::tokens::{color, size};

use super::{Canvas, HEIGHT, LAVENDER, Rect, TEXT, WIDTH, blend, rgb};

const PANEL: u32 = rgb(color::CARD_PANEL);
const SILVER: u32 = rgb(color::SILVER);
const GLOW: u32 = rgb(color::GLOW);

#[derive(Clone, Copy)]
pub(super) enum Face {
    Field,
    Primary,
    Secondary,
    Disabled,
}

fn mix(a: u32, b: u32, weight: f32) -> u32 {
    blend(a, b, (255.0 * weight) as u8)
}

// The shadow, rim and inner reflection all follow the same rounded edge.
// The distance is negative inside the face.
fn distance(Rect(_, _, w, h): Rect, radius: f32, u: f32, v: f32) -> f32 {
    let dx = radius - u.min(w as f32 - u);
    let dy = radius - v.min(h as f32 - v);
    let corner = if dx.min(dy) > 0.0 {
        (dx * dx + dy * dy).sqrt()
    } else {
        dx.max(dy)
    };
    corner - radius
}

impl Canvas<'_> {
    pub(super) fn rect(&mut self, rect: Rect, radius: u32, color: u32) {
        let scale = self.scale;
        let radius = radius.min(rect.2 / 2).min(rect.3 / 2) as f32;
        self.shade(rect, |u, v, bg| {
            mix(bg, color, 0.5 - distance(rect, radius, u, v) * scale)
        });
    }

    // Use physical pixel centers so the bevel and glint stay symmetric at
    // fractional desktop scales.
    fn shade(&mut self, Rect(x, y, w, h): Rect, paint: impl Fn(f32, f32, u32) -> u32) {
        let left = self.px(x);
        let right = self.px(x + w);
        for row in self.px(y)..self.px(y + h) {
            let start = row * self.stride;
            let v = (row as f32 + 0.5) / self.scale - y as f32;
            for (i, pixel) in self.pixels[start + left..start + right]
                .iter_mut()
                .enumerate()
            {
                let u = ((left + i) as f32 + 0.5) / self.scale - x as f32;
                *pixel = paint(u, v, *pixel);
            }
        }
    }

    pub(super) fn panel(&mut self) {
        self.pixels.fill(PANEL);
        for row in 0..self.px(HEIGHT) {
            let t = row as f32 / self.px(HEIGHT) as f32;
            let start = row * self.stride;
            self.pixels[start..start + self.stride].fill(mix(
                PANEL,
                rgb(color::FIELD),
                0.46 * (1.0 - t),
            ));
        }
        self.shade(Rect(0, 0, WIDTH, 94), |x, y, bg| {
            let light = (1.0 - x / WIDTH as f32) * (1.0 - y / 94.0);
            mix(bg, SILVER, 0.15 * light)
        });
        let scale = self.scale;
        self.shade(Rect(24, 74, WIDTH - 48, 40), |x, y, bg| {
            let dx = (x - (WIDTH / 2 - 24) as f32).abs();
            let dy = (y - 20.0).abs();
            let fade = 1.0 - dx / (WIDTH / 2 - 24) as f32;
            let halo = (1.0 - dy / 16.0).max(0.0) * fade;
            let glow = mix(bg, GLOW, halo * halo * 0.36);
            let line = mix(glow, LAVENDER, fade * (0.5 + (0.6 - dy) * scale).max(0.0));
            let star = dx + dy + dx * dy;
            mix(line, TEXT, (8.0 - star) * scale * 0.5)
        });
    }

    pub(super) fn section_rule(&mut self, start: u32, y: u32) {
        let width = WIDTH - 32 - start;
        self.shade(Rect(start, y, width, 1), |x, _, bg| {
            mix(bg, LAVENDER, 0.55 * (1.0 - x / width as f32))
        });
    }

    pub(super) fn control(&mut self, rect: Rect, face: Face, light: Option<u32>) {
        let Rect(x, y, w, h) = rect;
        let disabled = matches!(face, Face::Disabled);
        let hover = light.is_some();
        let reflection = light.map_or(w as f32 * 0.24, |px| px as f32 - x as f32);
        let lit = matches!(face, Face::Primary) || hover;
        let (top, bottom, rim) = match face {
            Face::Field => (rgb(color::SECONDARY), rgb(color::FIELD), LAVENDER),
            Face::Primary => (rgb(color::PRIMARY), rgb(color::SELECTION), LAVENDER),
            Face::Secondary => (rgb(color::FIELD), PANEL, SILVER),
            Face::Disabled => (
                rgb(color::DISABLED),
                rgb(color::DISABLED),
                rgb(color::DISABLED_RIM),
            ),
        };
        let radius = size::FIELD_RADIUS;
        let scale = self.scale;
        let margin = 8;
        let bounds = Rect(x - margin, y - margin, w + 2 * margin, h + 2 * margin);
        self.shade(bounds, |u, v, bg| {
            let u = u - margin as f32;
            let v = v - margin as f32;
            let d = distance(rect, radius, u, v);
            let falloff = (1.0 - d.abs() / 8.0).max(0.0).powi(2);
            let outside = if lit {
                mix(bg, GLOW, falloff * if hover { 0.72 } else { 0.48 })
            } else {
                mix(bg, 0, falloff * 0.6 * (v / h as f32).clamp(0.0, 1.0))
            };
            if d * scale > 0.5 {
                return outside;
            }
            let t = v / h as f32;
            let mut fill = mix(top, bottom, t);
            let mut edge = rim;
            if !disabled {
                let glint = (1.0 - (u - reflection).abs() / 32.0).max(0.0) * (1.0 - t);
                edge = mix(if hover { LAVENDER } else { rim }, TEXT, glint);
                fill = mix(
                    fill,
                    if lit { GLOW } else { SILVER },
                    falloff * 0.32 + glint * 0.09,
                );
                if hover {
                    fill = mix(fill, GLOW, 0.24);
                }
            }
            let surface = mix(fill, edge, 0.5 + (d + 1.0) * scale);
            mix(surface, outside, 0.5 + d * scale)
        });
    }
}
