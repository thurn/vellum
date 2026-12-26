//! A flick over a mat of permanents. The session sees one release, after the player
//! has seen the landing. Only the held card and its shadow change on animation frames.

mod flight;
mod gesture;
mod layout;

use std::convert::Infallible;

pub use flight::{Card, Flight};
use game_table::faces::CARD_BACK;
use game_table::profiles::Profile;
use gesture::Hold;
use glam::Vec2;
use kit_base::data::pointer::ThrowTuning;
use kit_base::geometry::plane::ScreenPlane;
use kit_base::tokens::{color, type_style};
use kit_frame::frame::{FrameBuilder, Role};
use kit_scene::{Context, Feature};
use kit_ui::element::{Anchor, Element, Shown, row, text};
use kit_ui::input::{FaceId, FaceSize, Pointer, PointerPhase};
pub use layout::Layout;
use vellum_messages::Msg;
use vellum_protocol::prompt::{Click, ShapeBody};
use vellum_protocol::protocol::{DecisionId, ObjectId, Status};
use vellum_protocol::throw::Mat;

use super::{Command, Inputs};
use crate::hud::HudIn;

const UNITS_PER_MM: f32 = 100.0; // scene-literals: 100.0 converts millimeters to protocol coordinates.
const MILLIDEGREES: f32 = 1000.0; // scene-literals: 1000.0 converts degrees to the protocol angle.

pub const NAME: &str = "throw";

#[derive(Clone, Copy, Debug)]
pub struct Throw;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    decision: DecisionId,
    revision: u32,
    mat: Mat,
    seed: u32,
    face: FaceId,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Message {
    Grab(Grip),
    Begin(Grip, Vec2, u64),
    Sample(Pointer, Layout, u64),
    Cancel,
    Submit,
    Reset,
}

#[derive(Debug)]
enum Motion {
    Held(Hold),
    Flying(Flight),
    Sent(Flight),
}

#[derive(Debug, Default)]
pub struct State(Option<(Grip, Motion)>);

impl State {
    #[must_use]
    pub fn active(&self) -> bool {
        self.0.is_some()
    }

    #[must_use]
    pub fn sent(&self) -> bool {
        matches!(self.0, Some((_, Motion::Sent(_))))
    }

    #[must_use]
    pub fn held(&self) -> Option<Mat> {
        let (grip, Motion::Held(_)) = self.0.as_ref()? else {
            return None;
        };
        Some(grip.mat)
    }

    #[must_use]
    pub fn advance(
        &self,
        decision: Option<DecisionId>,
        revision: Option<u32>,
        now: u64,
        tuning: ThrowTuning,
    ) -> Option<Message> {
        let (grip, motion) = self.0.as_ref()?;
        if Some(grip.decision) != decision || Some(grip.revision) != revision {
            return Some(Message::Reset);
        }
        if let Motion::Flying(flight) = motion
            && flight.finished(tuning, now)
        {
            return Some(Message::Submit);
        }
        None
    }

    /// Returns whether this throw needs another frame.
    pub fn draw(
        &self,
        now: u64,
        profile: Profile,
        tuning: ThrowTuning,
        faces: &game_table::faces::Faces,
        plane: &ScreenPlane,
        builder: &mut FrameBuilder,
    ) -> bool {
        let Some((grip, motion)) = &self.0 else {
            return false;
        };
        let layout = Layout::new(profile, grip.mat, tuning);
        let card = Card {
            face: grip.face,
            faces,
            plane,
        };
        match motion {
            Motion::Held(hold) => card.held(layout, hold.release(now, layout), builder),
            Motion::Flying(flight) | Motion::Sent(flight) => {
                flight.draw(now, layout, &card, builder);
            }
        }
        !matches!(motion, Motion::Sent(_))
    }
}

#[derive(PartialEq)]
pub struct ViewKey {
    grip: Option<Grip>,
    layout: Option<Layout>,
    cells: Vec<(String, FaceId)>,
    label: String,
}

fn source(input: &HudIn) -> Option<ObjectId> {
    let Status::Deciding { decision } = &input.view?.status else {
        return None;
    };
    decision
        .source
        .or_else(|| input.prompt?.about.first().copied())
}

pub(super) fn faces<'a>(
    input: &'a HudIn,
    cells: &'a [ObjectId],
) -> impl Iterator<Item = Option<FaceId>> + 'a {
    cells.iter().copied().chain(source(input)).map(|slot| {
        let view = input.view?;
        let object = view.objects.iter().find(|object| object.slot == slot)?;
        input.faces?.find_object_in_view(object, view)
    })
}

impl Feature for Throw {
    const SOURCE: &'static str = file!();
    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs<'a>;
    type ViewKey = ViewKey;
    type Command = Command;
    type Request = Infallible;

    fn update(
        state: &mut State,
        message: &Message,
        context: &mut Context<'_, Command, Infallible>,
    ) -> bool {
        match *message {
            Message::Begin(grip, point, now) if !state.active() => {
                state.0 = Some((grip, Motion::Held(Hold::new(now, point, grip.seed))));
            }
            Message::Sample(pointer, layout, now) => {
                let Some((_, motion)) = &mut state.0 else {
                    return false;
                };
                let Motion::Held(hold) = motion else {
                    return false;
                };
                hold.sample(now, pointer.position, layout);
                if pointer.phase != PointerPhase::Up {
                    return false;
                }
                *motion = Motion::Flying(Flight::new(hold.release(now, layout), now));
            }
            Message::Submit => {
                if let Some((grip, Motion::Flying(flight))) = state.0 {
                    context.command(Command::Click(Click::Throw {
                        release: flight.release,
                    }));
                    state.0 = Some((grip, Motion::Sent(flight)));
                }
                return false;
            }
            Message::Cancel if state.held().is_some() => state.0 = None,
            Message::Reset => state.0 = None,
            _ => return false,
        }
        true
    }

    fn view_key(state: &State, inputs: &Inputs<'_>) -> ViewKey {
        let input = &inputs.hud;
        let mut key = ViewKey {
            grip: None,
            layout: None,
            cells: Vec::new(),
            label: String::new(),
        };
        let Some(prompt) = input.prompt else {
            return key;
        };
        let ShapeBody::Throw {
            mat, columns, sway, ..
        } = &prompt.body
        else {
            return key;
        };
        let Some(Status::Deciding { decision }) = input.view.map(|view| &view.status) else {
            return key;
        };
        let surface = Mat {
            cards: u16::try_from(mat.len()).unwrap_or(u16::MAX),
            columns: (*columns).max(1),
        };
        key.layout = Some(Layout::new(
            input.profile,
            surface,
            input.data.pointer.throw,
        ));
        let mut pictures = faces(input, mat);
        key.cells = (1..=surface.cards)
            .zip(pictures.by_ref())
            .map(|(number, face)| {
                let name = input.words.format(&Msg::prompt_throw_cell(i64::from(number)));
                (name, face.unwrap_or(CARD_BACK))
            })
            .collect();
        let face = pictures.next().flatten();
        let grip = Grip {
            decision: decision.id,
            revision: prompt.revision,
            mat: surface,
            seed: *sway,
            face: face.unwrap_or(CARD_BACK),
        };
        match state.0.as_ref().filter(|(active, _)| *active == grip) {
            None => {
                key.grip = Some(grip);
                key.label = input.words.format(&Msg::prompt_flick_to_throw());
            }
            Some((_, Motion::Flying(flight) | Motion::Sent(flight)))
                if !flight.rest.turned_over() =>
            {
                key.label = input.words.format(&Msg::prompt_didnt_turn_over());
            }
            _ => {}
        }
        key
    }

    fn view(state: &State, inputs: Inputs<'_>) -> Element {
        let key = Self::view_key(state, &inputs);
        let Some(layout) = key.layout else {
            return row();
        };
        let size = inputs.hud.window.size;
        let mut shade = row()
            .name("shade")
            .width(size.width)
            .height(size.height)
            .background(color::TRAY_SHADE);
        shade.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
        let mut screen = row().name(NAME).waits().child(shade);
        for (index, (name, face)) in (0..layout.mat.cards).zip(key.cells) {
            let rect = layout.cell(index);
            let mut cell = row()
                .name(&name)
                .width(rect.width)
                .height(rect.height);
            cell.anchor = Some(Anchor::Point(rect.centre(), Vec2::splat(0.5)));
            cell.shows = Some(Shown::Face(face, FaceSize::Full));
            screen = screen.child(cell);
        }
        if !key.label.is_empty() {
            let mut label = text(&key.label).style(type_style::TITLE);
            label.anchor = Some(Anchor::Point(layout.heading, Vec2::splat(0.5)));
            screen = screen.child(label);
        }
        if let Some(grip) = key.grip {
            let size = layout.size();
            let mut source = row().width(size.x).height(size.y);
            source.shows = Some(Shown::Face(grip.face, FaceSize::Full));
            source.anchor = Some(Anchor::Point(layout.home, Vec2::splat(0.5)));
            let mut target = Element::new(Role::Button)
                .name(&key.label)
                .background([0; 4])
                .border(([0; 4], 0.0))
                .width(size.x.max(layout.target))
                .height(size.y.max(layout.target))
                .on_press(Message::Grab(grip));
            target.anchor = source.anchor;
            screen = screen.child(source).child(target);
        }
        screen
    }
}
