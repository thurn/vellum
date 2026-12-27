//! A flick over a mat of permanents. The session sees one release, after the player
//! has seen the landing. Only the held card and its shadow change on animation frames.

mod flight;
mod gesture;
mod layout;
mod state;
mod watch;

use std::convert::Infallible;

pub use flight::{Card, Flight};
use game_table::faces::CARD_BACK;
use glam::Vec2;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::Role;
use kit_scene::{Context, Feature};
use kit_ui::element::{Anchor, Element, Shown, row, text};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::button;
pub use layout::Layout;
use state::Motion;
pub use state::{Grip, Message, State};
use vellum_messages::Msg;
use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::protocol::{ObjectId, Status};
use vellum_protocol::throw::Mat;
pub use watch::draw as draw_watched;

use super::{Command, Inputs};
use crate::hud::HudIn;

const UNITS_PER_MM: f32 = 100.0; // scene-literals: 100.0 converts millimeters to protocol coordinates.
const MILLIDEGREES: f32 = 1000.0; // scene-literals: 1000.0 converts degrees to the protocol angle.

pub const NAME: &str = "throw";

#[derive(Clone, Copy, Debug)]
pub struct Throw;

#[derive(PartialEq)]
pub struct ViewKey {
    layout: Option<Layout>,
    cells: Vec<(String, FaceId)>,
    label: String,
    /// The card waiting to be picked up, and whether its picture still lies there.
    pickup: Option<(Grip, bool)>,
    practice: Option<Control>,
    auto_throw: Option<Control>,
}

/// One of the two buttons beside the card.
#[derive(PartialEq)]
struct Control {
    grip: Grip,
    label: String,
    enabled: bool,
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

/// The card lying where it waits to be picked up.
fn picture(grip: Grip, layout: Layout) -> Element {
    let size = layout.size();
    let mut source = row().width(size.x).height(size.y);
    source.shows = Some(Shown::Face(grip.face, FaceSize::Full));
    source.anchor = Some(Anchor::Point(layout.home, Vec2::splat(0.5)));
    source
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
        state.update(message, context)
    }

    fn view_key(state: &State, inputs: &Inputs<'_>) -> ViewKey {
        let input = &inputs.hud;
        let mut key = ViewKey {
            layout: None,
            cells: Vec::new(),
            label: String::new(),
            pickup: None,
            practice: None,
            auto_throw: None,
        };
        let Some(prompt) = input.prompt else {
            return key;
        };
        let ShapeBody::Throw {
            mat,
            columns,
            sway,
            practice,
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
            input.font_scale,
        ));
        let mut pictures = faces(input, mat);
        key.cells = (1..=surface.cards)
            .zip(pictures.by_ref())
            .map(|(number, face)| {
                let name = input
                    .words
                    .format(&Msg::prompt_throw_cell(i64::from(number)));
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
            practice: *practice,
        };
        let motion = state.motion(grip);
        match motion {
            None | Some(Motion::Aiming(_) | Motion::Charging(_)) => {
                key.label = input.words.format(&Msg::prompt_flick_to_throw());
                if state.ready(grip) || matches!(motion, Some(Motion::Charging(_))) {
                    key.pickup = Some((grip, motion.is_none()));
                }
            }
            Some(Motion::Practicing(flight) | Motion::Flying(flight) | Motion::Sent(flight))
                if !flight.rest.turned_over() =>
            {
                key.label = input.words.format(&Msg::prompt_didnt_turn_over());
            }
            _ => {}
        }
        let answered = motion.is_some_and(Motion::answered);
        let practicing = state.practicing(grip.decision);
        let left = state.left(grip);
        let label = match (practicing, left) {
            (false, None) => Msg::prompt_practice(),
            (false, Some(left)) => Msg::prompt_practice_left(i64::from(left)),
            (true, None) => Msg::prompt_done_practicing(),
            (true, Some(left)) => Msg::prompt_done_practicing_left(i64::from(left)),
        };
        key.practice = Some(Control {
            grip,
            label: input.words.format(&label),
            enabled: !answered && (practicing || left != Some(0)),
        });
        key.auto_throw = Some(Control {
            grip,
            label: input.words.format(&Msg::prompt_auto_throw()),
            enabled: !answered && !matches!(motion, Some(Motion::Held(_))),
        });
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
            let mut cell = row().name(&name).width(rect.width).height(rect.height);
            cell.anchor = Some(Anchor::Point(rect.centre(), Vec2::splat(0.5)));
            cell.shows = Some(Shown::Face(face, FaceSize::Full));
            screen = screen.child(cell);
        }
        if !key.label.is_empty() {
            let mut label = text(&key.label).style(type_style::TITLE);
            label.anchor = Some(Anchor::Point(layout.heading, Vec2::new(0.5, 0.0)));
            screen = screen.child(label);
        }
        if let Some((grip, lies)) = key.pickup {
            let size = layout.size();
            if lies {
                screen = screen.child(picture(grip, layout));
            }
            let mut target = Element::new(Role::Button)
                .name(&key.label)
                .background([0; 4])
                .border(([0; 4], 0.0))
                .width(size.x.max(layout.target))
                .height(size.y.max(layout.target))
                .on_press(Message::Grab(grip));
            target.anchor = Some(Anchor::Point(layout.home, Vec2::splat(0.5)));
            screen = screen.child(target);
        }
        let [(left, lean), (right, trail)] = layout.buttons;
        let controls = [
            (
                key.practice,
                left,
                lean,
                Message::TogglePractice as fn(_) -> _,
            ),
            (key.auto_throw, right, trail, Message::AutoThrow),
        ];
        for (control, point, pivot, message) in controls {
            let Some(control) = control else {
                continue;
            };
            let mut element = button(&control.label)
                .min_width(layout.target.max(space::L))
                .height(size::BUTTON_HEIGHT.max(layout.target))
                .on_press(message(control.grip));
            element.enabled = control.enabled;
            element.anchor = Some(Anchor::Point(point, Vec2::new(pivot, 0.5)));
            screen = screen.child(element);
        }
        screen
    }
}
