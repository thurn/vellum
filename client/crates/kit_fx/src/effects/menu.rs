//! The local light and the height of each menu surface follow the same clock.
//! Only time spent displaying the menu advances its dust. The pointer's light and
//! the ripple of a press are the only lights on a control, besides the glint that
//! runs along the rim of a bare face (a HUD button over the table, with no card).

use glam::Vec2;
use kit_base::atlas::Tier;
use kit_base::geometry::Rect;
use kit_base::geometry::plane::ScreenPlane;
use kit_base::paint::MenuSurface;
use kit_base::tokens::color;
use kit_frame::frame::{
    Band, Draw, ElementId, FrameBuilder, LAYER_ELEMENTS, MenuFace, MenuLight, MenuRipple, StateBits,
};

use super::{light, particles::mix};

const MS: u64 = 1_000_000;
const PRESS: u64 = 72 * MS;
const RELEASE: u64 = 144 * MS;
const APPROACH: u64 = 120 * MS;
const FOLLOW: u64 = 52 * MS;
const FOCUS: u64 = 100 * MS;
/// How long the light of a press takes to spread across a control and fade.
const RIPPLE: u64 = 650 * MS;
/// The pointer's light over a hovered control, below a press's full contact.
const HOVER_LIGHT: f32 = 0.5;
/// How long a glint takes to run along a bare face's rim.
const GLINT: u64 = 900 * MS;
/// The motes beside one lit bare face, and in the whole frame.
const FACE_MOTES: u32 = 8;
const FRAME_MOTES: u32 = 16;
/// How far a mote's halo may reach from the edge of its bare face, in points.
const MOTE_REACH: f32 = 24.0;

#[expect(
    clippy::cast_precision_loss,
    reason = "At most twelve seconds of motion"
)]
fn seconds(nanos: u64) -> f32 {
    nanos as f32 / 1_000_000_000.0
}

/// A critically damped spring. Only retargeting changes the initial conditions,
/// so sampling intermediate frames cannot affect the result.
#[derive(Clone, Copy)]
struct Spring {
    from: f32,
    velocity: f32,
    goal: f32,
    start: u64,
    duration: u64,
}

impl Spring {
    fn at(goal: f32) -> Self {
        Self {
            from: goal,
            velocity: 0.0,
            goal,
            start: 0,
            duration: 0,
        }
    }

    fn sample(self, now: u64) -> (f32, f32) {
        let elapsed = now.saturating_sub(self.start);
        if elapsed >= self.duration {
            return (self.goal, 0.0);
        }
        // Ten time constants leave less than a thousandth of the displacement.
        // Velocity is in points per second, including across duration changes.
        let time = seconds(elapsed);
        let rate = 10.0 / seconds(self.duration);
        let delta = self.from - self.goal;
        let slope = self.velocity + rate * delta;
        let decay = (-rate * time).exp();
        (
            self.goal + (delta + slope * time) * decay,
            (self.velocity - slope * rate * time) * decay,
        )
    }

    fn follow(&mut self, goal: f32, now: u64, duration: u64) -> f32 {
        let (from, velocity) = self.sample(now);
        if self.goal.to_bits() != goal.to_bits() {
            *self = Self {
                from,
                velocity,
                goal,
                start: now,
                duration,
            };
        }
        from
    }
}

struct Reflection {
    x: Spring,
    y: Spring,
    intensity: Spring,
}

impl Reflection {
    fn at(light: MenuLight) -> Self {
        Self {
            x: Spring::at(light.position.x),
            y: Spring::at(light.position.y),
            intensity: Spring::at(light.intensity),
        }
    }

    fn follow(&mut self, goal: Option<MenuLight>, now: u64, duration: u64) -> MenuLight {
        let target = goal.unwrap_or(MenuLight {
            position: Vec2::new(self.x.goal, self.y.goal),
            intensity: 0.0,
        });
        MenuLight {
            position: Vec2::new(
                self.x.follow(target.position.x, now, duration),
                self.y.follow(target.position.y, now, duration),
            ),
            intensity: self
                .intensity
                .follow(target.intensity, now, duration)
                .clamp(0.0, 1.0),
        }
    }
}

/// Created when the menu opens. The frame's draw buffer holds the particle quads.
pub struct Motion {
    previous: Option<u64>,
    elapsed: u64,
    heights: Vec<(ElementId, Spring)>,
    reflection: Option<Reflection>,
    /// Each control's latest press: where it landed and when.
    ripples: Vec<(ElementId, Vec2, u64)>,
    /// The controls held in the last frame and in this one, to find a new press.
    held: [Vec<ElementId>; 2],
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            previous: None,
            elapsed: 0,
            heights: Vec::with_capacity(LAYER_ELEMENTS),
            reflection: None,
            ripples: Vec::with_capacity(4),
            held: [Vec::with_capacity(4), Vec::with_capacity(4)],
        }
    }
}

impl Motion {
    /// Forget the last tick even if the host sends no frame while suspended.
    pub fn pause(&mut self) {
        self.previous = None;
        self.heights.clear();
        self.reflection = None;
        self.ripples.clear();
        self.held.iter_mut().for_each(Vec::clear);
    }

    /// Sample the resolved surfaces and draw dust where the text leaves space. A frame with a
    /// panel face is a menu card. A frame with none but some bare faces is the table's HUD,
    /// whose buttons rise, sink, glint and gather motes on their own. Any other frame has
    /// nothing to move.
    pub fn write(
        &mut self,
        now: u64,
        home: bool,
        pointer: Option<Vec2>,
        focus: Option<ElementId>,
        plane: &ScreenPlane,
        builder: &mut FrameBuilder<'_>,
    ) {
        let faces = builder.menu_faces_mut();
        let panel = faces
            .iter()
            .find(|face| face.material == MenuSurface::Panel)
            .map(|panel| (panel.rect, panel.opacity, panel.id.0));
        if panel.is_none() && !faces.iter().any(|face| face.bare) {
            self.pause();
            return;
        }
        let reduced = builder.reduced_motion();
        if reduced {
            self.pause();
        } else {
            if let Some(previous) = self.previous.replace(now) {
                self.elapsed = self.elapsed.saturating_add(now.saturating_sub(previous));
            }
            builder.animate_ambient();
        }
        let position = match focus {
            Some(id) => builder.menu_center(id),
            None => pointer,
        };
        let mut intensity = if focus.is_some() { 0.7 } else { 0.35 };
        let faces = builder.menu_faces_mut();
        for (index, face) in faces.iter_mut().enumerate() {
            let (offset, duration) = response(face);
            let rise = if reduced {
                offset
            } else {
                face.ripple = self.ripple(face, pointer, now);
                face.glint = glint(face, self.elapsed);
                let height = self.height(index, face.id, offset);
                height.follow(offset, now, duration)
            };
            // Both pages keep their layout. The outgoing surfaces recede as
            // they fade and the incoming ones rise from the panel.
            face.elevation = (face.elevation + rise).max(0.0) * face.opacity;
            if face.state.has(StateBits::HELD) {
                intensity = 1.0;
            } else if face.state.has(StateBits::HOVERED) {
                intensity = f32::max(intensity, HOVER_LIGHT);
            }
        }
        self.heights.truncate(faces.len());
        self.ripples
            .retain(|&(_, _, start)| now.saturating_sub(start) < RIPPLE);
        let [last, current] = &mut self.held;
        std::mem::swap(last, current);
        current.clear();
        let target = position.map(|position| MenuLight {
            position,
            intensity,
        });
        if let Some(light) = target {
            self.reflection.get_or_insert_with(|| Reflection::at(light));
        }
        if let Some(reflection) = &mut self.reflection {
            let duration = if focus.is_some() { FOCUS } else { FOLLOW };
            let light = reflection.follow(target, now, duration);
            if light.intensity > 0.0 {
                builder.menu_light(light);
            } else {
                self.reflection = None;
            }
        }
        if reduced {
            return;
        }
        if let Some((rect, opacity, seed)) = panel {
            let light = if home {
                Dust::Actions(
                    builder
                        .menu_faces_mut()
                        .iter()
                        .find(|face| {
                            face.material == MenuSurface::Button
                                && (face.focus_visible || face.state.has(StateBits::HOVERED))
                                && face.rect.x >= rect.x
                                && face.rect.x + face.rect.width <= rect.x + rect.width
                        })
                        .map(|face| face.rect),
                )
            } else {
                Dust::Header
            };
            dust(builder, plane, rect, opacity, seed, self.elapsed, light);
        } else {
            motes(builder, plane, self.elapsed);
        }
    }

    /// Start a ripple where a press lands on a control, at the pointer when it is over the
    /// control and otherwise at the control's center, and give the one in flight.
    fn ripple(&mut self, face: &MenuFace, pointer: Option<Vec2>, now: u64) -> Option<MenuRipple> {
        let pressed = face.state.has(StateBits::HELD)
            && matches!(face.material, MenuSurface::Button | MenuSurface::Field)
            && !face.state.has(StateBits::DISABLED);
        if pressed {
            let [last, current] = &mut self.held;
            if !last.contains(&face.id) {
                let rect = face.rect;
                let over = |p: &Vec2| {
                    (rect.x..=rect.x + rect.width).contains(&p.x)
                        && (rect.y..=rect.y + rect.height).contains(&p.y)
                };
                let center = Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
                let origin = pointer.filter(over).unwrap_or(center);
                self.ripples.retain(|(id, _, _)| *id != face.id);
                self.ripples.push((face.id, origin, now));
            }
            current.push(face.id);
        }
        let &(_, origin, start) = self.ripples.iter().find(|(id, _, _)| *id == face.id)?;
        let age = now.saturating_sub(start);
        (age < RIPPLE).then(|| MenuRipple {
            origin,
            progress: seconds(age) / seconds(RIPPLE),
        })
    }

    /// Usually the retained layout produces the previous order. When it
    /// changes, match by identity so a new row cannot inherit another's press.
    fn height(&mut self, index: usize, id: ElementId, initial: f32) -> &mut Spring {
        if let Some(at) = self.heights[index..].iter().position(|(key, _)| *key == id) {
            self.heights.swap(index, index + at);
        } else {
            self.heights.push((id, Spring::at(initial)));
            let last = self.heights.len() - 1;
            self.heights.swap(index, last);
        }
        &mut self.heights[index].1
    }
}

fn response(face: &MenuFace) -> (f32, u64) {
    if !matches!(face.material, MenuSurface::Button | MenuSurface::Field)
        || face.state.has(StateBits::DISABLED)
        || face.state.has(StateBits::PASSES)
    {
        (0.0, RELEASE)
    } else if face.state.has(StateBits::HELD) {
        (-1.0, PRESS)
    } else if face.focus_visible || face.state.has(StateBits::HOVERED) {
        (1.0, APPROACH)
    } else {
        (0.0, RELEASE)
    }
}

/// How far the glint along a bare control's rim has run, while one runs. Each face catches
/// one every 6 to 12 seconds, at a phase of its own so that a row of buttons never glints
/// together.
fn glint(face: &MenuFace, elapsed: u64) -> Option<f32> {
    if !face.bare
        || !matches!(face.material, MenuSurface::Button | MenuSurface::Field)
        || face.state.has(StateBits::DISABLED)
    {
        return None;
    }
    let seed = face.id.0;
    let period = 6_000 + mix(seed ^ 0xb) % 6_000;
    let progress = phase(seed ^ 0xc, elapsed, period) / seconds(GLINT);
    (progress < 1.0).then_some(progress)
}

fn phase(seed: u32, elapsed: u64, period_ms: u32) -> f32 {
    let period = u64::from(period_ms) * MS;
    let offset = u64::from(mix(seed) % period_ms) * MS;
    seconds((elapsed % period + offset) % period)
}

fn unit(seed: u32) -> f32 {
    f32::from(mix(seed).to_le_bytes()[0]) / 255.0
}

/// The title divider sheds light over a form. On the home page particles
/// gather along the lit button, following the active input device.
#[derive(Clone, Copy)]
enum Dust {
    Header,
    Actions(Option<Rect>),
}

impl Dust {
    fn position(self, panel: Rect, key: u32, i: u32, age: f32, size: f32) -> Rect {
        let drift = (age - 0.5) * (unit(key ^ 3) - 0.5);
        let (x, y) = match self {
            Self::Actions(Some(face)) if !i.is_multiple_of(5) => {
                let x = unit(key ^ 4);
                let end = if x < 0.5 {
                    x * x
                } else {
                    1.0 - (1.0 - x) * (1.0 - x)
                };
                let edge = if i.is_multiple_of(2) {
                    face.y
                } else {
                    face.y + face.height
                };
                (
                    face.x + face.width * (end + drift * 0.08),
                    edge + face.height * ((unit(key ^ 5) - 0.5) * 0.55 + (0.5 - age) * 0.32),
                )
            }
            Self::Actions(_) => (
                panel.x + panel.width * (0.04 + unit(key ^ 4) * 0.92 + drift * 0.08),
                panel.y + panel.height * (0.11 + unit(key ^ 5) * 0.79 + (0.5 - age) * 0.12),
            ),
            Self::Header if i.is_multiple_of(4) => (
                panel.x + panel.width * (0.86 + 0.09 * unit(key ^ 4) + drift * 0.08),
                panel.y + panel.height * (0.17 + 0.28 * unit(key ^ 5) + (0.5 - age) * 0.08),
            ),
            Self::Header => (
                panel.x + panel.width * (0.08 + 0.8 * unit(key ^ 4) + drift * 0.15),
                panel.y + panel.height * (0.10 + 0.06 * unit(key ^ 5) + (0.5 - age) * 0.04),
            ),
        };
        Rect {
            x,
            y,
            width: size,
            height: size,
        }
    }
}

fn dust(
    builder: &mut FrameBuilder<'_>,
    plane: &ScreenPlane,
    panel: Rect,
    opacity: f32,
    seed: u32,
    elapsed: u64,
    light: Dust,
) {
    let count = if builder.tier() == Tier::Enhanced {
        if panel.height < kit_base::tokens::size::AMETHYST_REFERENCE * 0.7 {
            30
        } else if matches!(light, Dust::Actions(None)) {
            22
        } else {
            80
        }
    } else {
        8
    };
    builder.clear_owner();
    for i in 0..count {
        let key = mix(seed ^ i);
        let life = 3_000 + mix(key) % 4_000;
        let age = phase(key ^ 1, elapsed, life) / seconds(u64::from(life) * MS);
        let depth = unit(key ^ 2);
        let size = match light {
            Dust::Actions(_) => 0.95 + 1.75 * depth,
            Dust::Header => 1.3 + 2.0 * depth,
        };
        let rect = light.position(panel, key, i, age, size);
        // Keep even a mote's soft edge away from letters, popup content and
        // controls: motes drift only in the background.
        if builder
            .written_lines()
            .any(|(line, _)| near(rect, line.rect))
            || builder.control_bounds().any(|bounds| near(rect, bounds))
            || builder
                .menu_faces_mut()
                .iter()
                .any(|face| face.material == MenuSurface::Popup && near(rect, face.rect))
        {
            continue;
        }
        let alpha = opacity * (0.24 + depth * 0.43) * (age * std::f32::consts::PI).sin();
        let color = if i % 3 == 0 {
            color::AMETHYST_GLOW
        } else {
            color::AMETHYST_HEADING
        };
        mote(builder, plane, rect, color, alpha, i < 8);
    }
}

/// Motes drift beside each bare primary button: at most
/// `FACE_MOTES` for one face and `FRAME_MOTES` in the frame, each with its halo within
/// `MOTE_REACH` points of the face's edge, above or below it, and never over a label or
/// another control.
fn motes(builder: &mut FrameBuilder<'_>, plane: &ScreenPlane, elapsed: u64) {
    builder.clear_owner();
    let mut drawn = 0;
    for index in 0..builder.menu_faces_mut().len() {
        let face = &builder.menu_faces_mut()[index];
        // The motes are violet, the primary's light, so a hovered or focused button that is not
        // the primary has none: it would read as a second primary.
        let lit = face.bare
            && face.material == MenuSurface::Button
            && !face.state.has(StateBits::DISABLED)
            && face.state.has(StateBits::PRIMARY);
        if !lit {
            continue;
        }
        let (face, opacity, seed) = (face.rect, face.opacity, face.id.0);
        for i in 0..FACE_MOTES {
            if drawn == FRAME_MOTES {
                return;
            }
            let key = mix(seed ^ i);
            let life = 3_000 + mix(key) % 4_000;
            let age = phase(key ^ 1, elapsed, life) / seconds(u64::from(life) * MS);
            let depth = unit(key ^ 2);
            let size = 0.95 + 1.75 * depth;
            // The halo is four times the dot, so the dot keeps that much back from the reach.
            let room = MOTE_REACH - 1.5 * size - size;
            // Clear of the face's own bounds, which `near` pads by four points.
            let out = 5.0 + (room - 5.0) * (0.75 * unit(key ^ 5) + 0.25 * age);
            let drift = (age - 0.5) * (unit(key ^ 3) - 0.5) * 8.0;
            let x = face.x + (face.width - size) * unit(key ^ 4) + drift;
            let y = if i.is_multiple_of(2) {
                face.y - out - size
            } else {
                face.y + face.height + out
            };
            let rect = Rect {
                x,
                y,
                width: size,
                height: size,
            };
            if builder
                .written_lines()
                .any(|(line, _)| near(rect, line.rect))
                || builder.control_bounds().any(|bounds| near(rect, bounds))
            {
                continue;
            }
            let alpha = opacity * (0.24 + depth * 0.43) * (age * std::f32::consts::PI).sin();
            let color = if i % 3 == 0 {
                color::AMETHYST_GLOW
            } else {
                color::AMETHYST_HEADING
            };
            // These motes are Enhanced-only: Baseline draws no motes beside a HUD button, so
            // the records are tier-only and the cross-tier parity check skips them.
            mote(builder, plane, rect, color, alpha, false);
            drawn += 1;
        }
    }
}

/// A mote's dot inside two soft halos. `both_tiers` says whether Baseline draws it too; a mote
/// beside a HUD button is drawn in Enhanced only.
fn mote(
    builder: &mut FrameBuilder<'_>,
    plane: &ScreenPlane,
    rect: Rect,
    color: [u8; 4],
    alpha: f32,
    both_tiers: bool,
) {
    let size = rect.width;
    for scale in [4.0, 2.0] {
        let diameter = size * scale;
        let pad = (diameter - size) / 2.0;
        let halo = Rect {
            x: rect.x - pad,
            y: rect.y - pad,
            width: diameter,
            height: diameter,
        };
        let glow = Draw::panel(
            plane.layer_transform(halo),
            light::fade(color::AMETHYST_GLOW, alpha * 0.27 / scale),
            [0; 4],
            Vec2::splat(diameter),
            diameter / 2.0,
            0.0,
        );
        if both_tiers {
            builder.draw(Band::Layer, glow);
        } else {
            builder.draw_tier_only(Band::Layer, glow);
        }
    }
    let dot = Draw::panel(
        plane.layer_transform(rect),
        light::fade(color, alpha),
        [0; 4],
        Vec2::splat(size),
        size * 0.5,
        0.0,
    );
    if both_tiers {
        builder.draw(Band::Layer, dot);
    } else {
        builder.draw_tier_only(Band::Layer, dot);
    }
}

fn near(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.width + 4.0
        && b.x < a.x + a.width + 4.0
        && a.y < b.y + b.height + 4.0
        && b.y < a.y + a.height + 4.0
}
