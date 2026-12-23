//! What the installer window shows at each moment. Three Vellum cards are dealt from below, fan
//! out and float while the download fills the bar, then gather into one as the game starts.

use super::Step;
use super::art::{Art, LAVENDER};
use super::canvas::{Canvas, Line, Pose, Rect, mix};

/// The window's size in logical points.
pub const WIDTH: f32 = 640.0;
pub const HEIGHT: f32 = 380.0;

const TEXT: u32 = 0x00f4_f2fa;
const VIOLET: u32 = 0x0089_55f2;
const BAR: Rect = Rect(120.0, 327.0, 400.0, 6.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Close,
    Retry,
}

const CORNER: Rect = Rect(598.0, 10.0, 32.0, 32.0);
const RETRY: Rect = Rect(208.0, 322.0, 106.0, 36.0);
const CLOSE: Rect = Rect(326.0, 322.0, 106.0, 36.0);

/// The state the window draws, advanced by [`Scene::tick`].
pub struct Scene {
    pub step: Step,
    /// Why the installation stopped, when it did.
    pub error: Option<String>,
    pub hover: Option<Button>,
    /// Whether the player asked Windows to show fewer animations.
    pub still: bool,
    /// Seconds since the window opened.
    clock: f32,
    /// The part of the bar that is drawn, which follows the progress smoothly.
    bar: f32,
    /// How far the cards have gathered, from 0 (a fan) to 1 (one card).
    gathered: f32,
}

impl Scene {
    pub fn new(still: bool) -> Self {
        Self {
            step: Step::Connecting,
            error: None,
            hover: None,
            still,
            clock: 0.0,
            bar: 0.0,
            gathered: 0.0,
        }
    }

    /// Advances every animation by `seconds`. The result does not depend on the frame rate.
    pub fn tick(&mut self, seconds: f32) {
        self.clock += seconds;
        let ending = self.step == Step::Starting;
        // The bar never runs backwards, even where a transfer starts again.
        let ahead = (self.step.fraction() - self.bar).max(0.0);
        self.bar += ahead * (1.0 - (-seconds * if ending { 16.0 } else { 7.0 }).exp());
        if ending && ahead < 0.004 {
            self.bar = 1.0;
        }
        let toward = if ending { seconds } else { -seconds } / 0.45;
        self.gathered = (self.gathered + toward).clamp(0.0, 1.0);
    }

    /// Whether the bar has visibly reached its end.
    pub fn full(&self) -> bool {
        self.bar >= 1.0
    }

    /// Starts again after an error.
    pub fn retry(&mut self) {
        self.step = Step::Connecting;
        self.error = None;
        self.hover = None;
        self.bar = 0.0;
    }

    pub fn hit(&self, point: (f32, f32)) -> Option<Button> {
        if CORNER.contains(point) || (self.error.is_some() && CLOSE.contains(point)) {
            Some(Button::Close)
        } else if self.error.is_some() && RETRY.contains(point) {
            Some(Button::Retry)
        } else {
            None
        }
    }

    pub fn paint(&self, canvas: &mut Canvas<'_>, art: &Art) {
        canvas.pixels.copy_from_slice(&art.backdrop);
        if !self.still {
            self.motes(canvas);
        }
        self.cards(canvas, art);
        self.corner(canvas);
        match &self.error {
            // An instant failure waits for the cards, which would cross its text.
            Some(why) if self.intro(0.0, 0.8) >= 1.0 => self.failure(canvas, art, why),
            _ => self.progress(canvas, art),
        }
    }

    /// Runs from 0 to 1 over `length` seconds, starting `delay` seconds after the window opened.
    fn intro(&self, delay: f32, length: f32) -> f32 {
        if self.still {
            1.0
        } else {
            ((self.clock - delay) / length).clamp(0.0, 1.0)
        }
    }

    fn cards(&self, canvas: &mut Canvas<'_>, art: &Art) {
        let gathered = ease_in_out(self.gathered);
        let fan = ease_out_back(self.intro(0.34, 0.62)) * (1.0 - gathered);
        let clock = if self.still { 0.0 } else { self.clock };
        // The middle card is dealt last, so it lands on top.
        for (order, side) in [(0.0, -1.0), (1.0, 1.0), (2.0, 0.0_f32)] {
            let dealt = ease_out(self.intro(order * 0.08, 0.5));
            let float = (clock * 1.25 + side * 0.9).sin() * 2.6 * dealt;
            let sway = 1.0 + 0.045 * (clock * 0.8).sin();
            let middle = side == 0.0;
            canvas.draw(
                &art.card,
                Pose {
                    x: WIDTH / 2.0 + side * 62.0 * fan * sway,
                    y: 132.0 + side.abs() * 11.0 * fan + float + (1.0 - dealt) * 210.0,
                    turn: side * 0.21 * fan * sway + (1.0 - dealt) * (0.5 - order * 0.35),
                    size: 1.0 + 0.05 * gathered * f32::from(middle),
                    opacity: (dealt * 2.5).min(1.0),
                    light: if middle { 1.0 } else { 0.74 },
                    glint: (middle && !self.still)
                        .then(|| ((clock - 0.9).max(-0.3) / 3.4).rem_euclid(1.0) * 4.0 - 0.3),
                },
            );
        }
    }

    /// Specks of light that rise slowly behind the cards.
    fn motes(&self, canvas: &mut Canvas<'_>) {
        let shown = self.intro(0.3, 1.2);
        for index in 0..18 {
            let seed = index as f32 * 0.618_034;
            let life = (seed * 3.7 + self.clock * (0.035 + 0.03 * seed.fract())).fract();
            let x = 50.0 + 540.0 * seed.fract() + 10.0 * (self.clock * 0.5 + index as f32).sin();
            let alpha = shown * 0.42 * (life * std::f32::consts::PI).sin();
            let radius = 2.0 + 2.6 * (seed * 7.3).fract();
            canvas.glow(x, HEIGHT * (1.0 - life), radius, LAVENDER, alpha);
        }
    }

    fn corner(&self, canvas: &mut Canvas<'_>) {
        // The corner button stays on the error screen, where its larger twin also lights up.
        let lit = self.hover == Some(Button::Close) && self.error.is_none();
        if lit {
            canvas.fill(CORNER, 8.0, 0.14, |_, _| LAVENDER);
        }
        let (x, y) = (CORNER.0 + CORNER.2 / 2.0, CORNER.1 + CORNER.3 / 2.0);
        let ink = if lit { 0.95 } else { 0.5 };
        let scale = canvas.scale;
        canvas.shade(CORNER, |u, v, under| {
            let (dx, dy) = ((u - x).abs(), (v - y).abs());
            // Two strokes 1.3 points wide, whose ends lie 5 points from the center.
            let stroke = (0.5 + (0.65 - (dx - dy).abs() * 0.707) * scale).clamp(0.0, 1.0);
            let end = (0.5 + (5.0 - dx.max(dy)) * scale).clamp(0.0, 1.0);
            mix(under, TEXT, ink * stroke * end)
        });
    }

    fn progress(&self, canvas: &mut Canvas<'_>, art: &Art) {
        let shown = ease_out(self.intro(0.28, 0.5));
        let rise = (1.0 - shown) * 14.0;
        title(canvas, art, "Vellum", 34.0, 262.0 + rise, shown);

        let shown = ease_out(self.intro(0.42, 0.5));
        let label = Line {
            font: &art.text,
            size: 14.0,
            spacing: 0.2,
            color: TEXT,
            alpha: shown,
        };
        canvas.text(&label, BAR.0, 314.0 + rise, 0.0, self.step.label());
        if self.bar > 0.0 {
            let percent = Line {
                color: LAVENDER,
                ..label
            };
            let share = format!("{}%", (self.bar * 100.0) as u32);
            canvas.text(&percent, BAR.0 + BAR.2, 314.0 + rise, 1.0, &share);
        }

        let round = BAR.3 / 2.0;
        canvas.fill(BAR, round, 0.55 * shown, |_, _| 0x000d_071e);
        canvas.fill(BAR, round, 0.1 * shown, |_, _| LAVENDER);
        // A light runs along the bar, across the empty part while nothing has arrived yet.
        let sheen = BAR.0 - 70.0 + (self.clock * 0.55).fract() * (BAR.2 + 140.0);
        let shine = |x: f32| (1.0 - (x - sheen).abs() / 62.0).max(0.0).powi(2);
        if self.bar <= 0.0 && !self.still {
            canvas.shade(BAR, |x, y, under| {
                let inside = f32::from(BAR.distance(round, x, y) < 0.0);
                mix(under, LAVENDER, 0.7 * shown * inside * shine(x))
            });
        }
        if self.bar > 0.0 {
            let filled = Rect(BAR.0, BAR.1, (BAR.2 * self.bar).max(BAR.3), BAR.3);
            let head = filled.0 + filled.2 - round;
            canvas.shade(
                Rect(filled.0 - 12.0, BAR.1 - 12.0, filled.2 + 24.0, BAR.3 + 24.0),
                |x, y, under| {
                    let near = (1.0 - filled.distance(round, x, y).max(0.0) / 12.0).max(0.0);
                    mix(under, VIOLET, 0.34 * shown * near * near)
                },
            );
            let still = self.still;
            canvas.fill(filled, round, shown, |x, _| {
                let color = mix(VIOLET, LAVENDER, ((x - BAR.0) / filled.2).powi(2));
                if still {
                    color
                } else {
                    mix(color, 0x00ff_ffff, 0.55 * shine(x))
                }
            });
            canvas.glow(head, BAR.1 + round, 15.0, LAVENDER, 0.5 * shown);
        }
    }

    fn failure(&self, canvas: &mut Canvas<'_>, art: &Art, why: &str) {
        title(canvas, art, "Installation failed", 26.0, 258.0, 1.0);
        let detail = Line {
            font: &art.text,
            size: 13.0,
            spacing: 0.1,
            color: LAVENDER,
            alpha: 0.9,
        };
        for (row, text) in why.lines().take(2).enumerate() {
            let text = detail.shorten(text, WIDTH - 96.0);
            canvas.text(&detail, WIDTH / 2.0, 284.0 + row as f32 * 19.0, 0.5, &text);
        }
        for (button, rect, name) in [
            (Button::Retry, RETRY, "Retry"),
            (Button::Close, CLOSE, "Close"),
        ] {
            let lit = self.hover == Some(button);
            let strength = match (button, lit) {
                (Button::Retry, false) => 0.85,
                (Button::Retry, true) => 1.0,
                (Button::Close, false) => 0.12,
                (Button::Close, true) => 0.3,
            };
            if lit {
                canvas.glow(
                    rect.0 + rect.2 / 2.0,
                    rect.1 + rect.3 / 2.0,
                    74.0,
                    VIOLET,
                    0.5,
                );
            }
            canvas.fill(rect, 9.0, 0.55, |_, _| LAVENDER);
            let face = Rect(rect.0 + 1.0, rect.1 + 1.0, rect.2 - 2.0, rect.3 - 2.0);
            canvas.fill(face, 8.0, 1.0, |_, y| {
                let down = (y - rect.1) / rect.3;
                mix(0x0024_1548, mix(VIOLET, 0x0059_2cb8, down), strength)
            });
            let line = Line {
                size: 14.5,
                color: TEXT,
                alpha: 1.0,
                spacing: 0.2,
                font: &art.text,
            };
            canvas.text(
                &line,
                rect.0 + rect.2 / 2.0,
                rect.1 + rect.3 / 2.0 + 5.0,
                0.5,
                name,
            );
        }
    }
}

fn title(canvas: &mut Canvas<'_>, art: &Art, text: &str, size: f32, y: f32, alpha: f32) {
    let line = Line {
        font: &art.title,
        size,
        spacing: 1.6,
        color: 0x000d_0520,
        alpha: alpha * 0.6,
    };
    canvas.text(&line, WIDTH / 2.0, y + 1.5, 0.5, text);
    let line = Line {
        color: TEXT,
        alpha,
        ..line
    };
    canvas.text(&line, WIDTH / 2.0, y, 0.5, text);
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(4)
}

fn ease_in_out(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Passes its end by a little and settles back.
fn ease_out_back(t: f32) -> f32 {
    let left = t - 1.0;
    1.0 + 2.2 * left.powi(3) + 1.2 * left.powi(2)
}
