//! The line under the orb of a player whose app has lost its link to a game that several
//! people's apps play: "Waiting for <name>", since the host's game waits at that player's
//! decisions until their app connects again. On the host's app a Let AI play button stands
//! under it, which hands the seat to the AI until the player is back (`Hosting::let_agent_play`),
//! and an Open seat button beside it, which lets a guest on another device take the seat
//! (`Hosting::reopen`).
//!
//! MTG Arena has no game of several human players, so this is listed under "Not seen in Arena".
//! It is a tooltip's label and an action button, as the life total's counters tip and the
//! prompts draw them, beside the player's orb.

use vellum_messages::Msg;
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer};
use vellum_protocol::protocol::Side;

use super::HudIn;
use super::counts::players::orb_point;
use crate::art::orb;
use glam::Vec2;
use kit_base::tokens::{size, space};
use kit_ui::element::{Align, Anchor, Element, Justify, column, row};
use kit_ui::widgets::{button, tip_label};

/// A press on Let AI play or Open seat under a waiting player's orb, for their seat in the room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    LetAgentPlay(u8),
    /// Open the seat for the player's guest on another device.
    OpenSeat(u8),
}

/// The room of the game this app plays with other people's apps, as the host last sent it, and
/// the seats this app has handed to the AI since their players dropped.
#[derive(Clone, Debug, Default)]
pub struct Room {
    view: Option<RoomView>,
    handed: Vec<u8>,
}

/// One player the game waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waiting<'a> {
    pub side: Side,
    /// Their seat in the room.
    pub seat: u8,
    pub name: &'a str,
}

impl Room {
    /// Takes the room the host sent. A seat whose player has connected again is no longer
    /// handed to the AI, since the host gives it back to them.
    pub fn set(&mut self, view: RoomView) {
        self.handed.retain(|&seat| {
            view.seats
                .get(usize::from(seat))
                .is_some_and(|s| !s.connected)
        });
        self.view = Some(view);
    }

    /// Notes that this app handed `seat` to the AI, which stops the game waiting for it.
    pub fn hand(&mut self, seat: u8) {
        if !self.handed.contains(&seat) {
            self.handed.push(seat);
        }
    }

    /// A human seat in the current game, relative to the viewer.
    #[must_use]
    pub fn player_name(&self, side: Side) -> Option<&str> {
        let view = self.view.as_ref()?;
        if !matches!(view.state, RoomState::Playing { .. }) || view.seats.is_empty() {
            return None;
        }
        let index = (usize::from(view.you) + side.index()) % view.seats.len();
        match &view.seats[index].player {
            SeatPlayer::Host { name } | SeatPlayer::Guest { name } => Some(name),
            SeatPlayer::Open | SeatPlayer::Agent => None,
        }
    }

    /// Whether this app hosts the room.
    #[must_use]
    pub fn hosts(&self) -> bool {
        self.view.as_ref().is_some_and(|view| {
            matches!(
                view.seats
                    .get(usize::from(view.you))
                    .map(|seat| &seat.player),
                Some(SeatPlayer::Host { .. })
            )
        })
    }

    /// Every other player the game is waiting for: a guest whose app is not connected while the
    /// room's game is on, and whose seat this app has not handed to the AI. Seats follow turn
    /// order, so a seat's side is how many seats after the viewer's it is.
    pub fn waiting(&self) -> impl Iterator<Item = Waiting<'_>> {
        let view = self
            .view
            .as_ref()
            .filter(|view| matches!(view.state, RoomState::Playing { .. }));
        let count = view.map_or(0, |view| view.seats.len());
        view.into_iter().flat_map(move |view| {
            view.seats.iter().enumerate().filter_map(move |(at, seat)| {
                let at = u8::try_from(at).ok()?;
                let SeatPlayer::Guest { name } = &seat.player else {
                    return None;
                };
                if seat.connected || at == view.you || self.handed.contains(&at) {
                    return None;
                }
                let after = (usize::from(at) + count - usize::from(view.you)) % count;
                Some(Waiting {
                    side: Side::new(u8::try_from(after).ok()?),
                    seat: at,
                    name,
                })
            })
        })
    }
}

/// The waiting line under each player the game waits for, with Let AI play on the host's app.
pub fn lines<'a>(input: &'a HudIn<'_>) -> impl Iterator<Item = Element> + 'a {
    let sides = input.badges.sides().collect::<Vec<_>>();
    let hosts = input.room.hosts();
    input
        .room
        .waiting()
        .filter(move |waiting| sides.contains(&waiting.side))
        .map(move |waiting| line(waiting, hosts, input))
}

/// The stable names of each side's waiting line and of its label in the tree.
const LINES: [&str; 6] = [
    "You waiting",
    "Opponent waiting",
    "Opponent 2 waiting",
    "Opponent 3 waiting",
    "Opponent 4 waiting",
    "Opponent 5 waiting",
];
const LABELS: [&str; 6] = [
    "waiting for You",
    "waiting for Opponent",
    "waiting for Opponent 2",
    "waiting for Opponent 3",
    "waiting for Opponent 4",
    "waiting for Opponent 5",
];

/// On the phone pager the two buttons side by side must fit the window at a large font scale,
/// so they are as wide as their labels instead of the usual 8 ems at least.
fn narrow(mut button: Element, pager: bool) -> Element {
    if pager {
        button.style.min_width = None;
    }
    button
}

/// One player's waiting line: the label, and the host's button beside it, in a row that stands
/// against the rim of their orb's core toward the middle of the window (below an orb in the window's top
/// half, above one in its bottom half), or across the middle band on the phone pager.
fn line(waiting: Waiting<'_>, hosts: bool, input: &HudIn<'_>) -> Element {
    let words = input.words;
    let label = tip_label(words.format(&Msg::hud_waiting_for(waiting.name)))
        .name(LABELS[waiting.side.index()]);
    let band = input
        .pager
        .zip(input.view)
        .and_then(|(_, view)| super::phase::middle_band(input.profile, view));
    let pager = band.is_some();
    // With buttons beside it the label is as tall as a button, its text centred, so they read
    // as one group rather than a small tag hanging next to taller buttons. On the phone pager
    // the buttons stand under the label, which keeps its own height.
    let label = if hosts && !pager {
        label
            .height(size::BUTTON_HEIGHT)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
    } else {
        label
    };
    let buttons = hosts.then(|| {
        [
            narrow(button(&words.format(&Msg::hud_let_ai_play())), pager)
                .on_press(Message::LetAgentPlay(waiting.seat)),
            narrow(button(&words.format(&Msg::hud_open_seat())), pager)
                .on_press(Message::OpenSeat(waiting.seat)),
        ]
    });
    let mut element = if pager {
        // The label and two buttons side by side are wider than a phone, so the buttons stand
        // in a row under the label.
        column()
            .name(LINES[waiting.side.index()])
            .align_items(Align::Center)
            .gap(space::S)
            .child(label)
            .children(buttons.map(|buttons| {
                // At a large font scale two buttons side by side are wider than the window.
                let stacked = input.font_scale > input.data.hud.waiting_stack_scale;
                (if stacked { column() } else { row() })
                    .align_items(Align::Center)
                    .gap(space::S)
                    .children(buttons)
            }))
    } else {
        row()
            .name(LINES[waiting.side.index()])
            .align_items(Align::Center)
            .gap(space::S)
            .child(label)
            .children(buttons.into_iter().flatten())
    };
    // On the phone pager the opponent's board lies under the badges' strip, so the line stands
    // in the middle band between the two boards instead.
    element.anchor = Some(if let Some(band) = band {
        let middle = band.centre();
        // At a large font scale the label and the button side by side are wider than the
        // band, so the row is at most as wide as the band and its label breaks onto lines.
        element.style.max_width = Some(band.width);
        Anchor::Point(middle, Vec2::splat(0.5))
    } else {
        // The line touches the rim of the orb's core (its bezel), as the combat banner hangs from
        // it, rather than the edge of the orb's art, whose glow reaches some way past the rim. In a
        // game of four players on a small window an opponent's back row begins just under the
        // art, so a line below the art would cover all but a sliver of a tapped land there.
        // The story `waiting-for-guest-as-guest` at 1024x640 holds this: its reachable check fails
        // when the line covers that land.
        let units = input.profile.data().play.life.orb_scale;
        let face = orb_point(waiting.side, input.profile)
            + Vec2::Y * orb::face_offset(waiting.side) * units;
        let rim = (size::ORB_HEIGHT / 2.0 + size::ORB_BEZEL) * units;
        // While combat damage is coming at the player, the badge that says how much stands on
        // the same rim of their orb, and the line stands past it.
        let badge = input
            .view
            .and_then(|view| game_play::hud::counts::incoming(view, waiting.side))
            .map(|_| {
                let measure = (input.window.safe_area.top, input.data.hud.incoming.line);
                super::players::incoming_span(waiting.side, input.profile, measure)
            });
        if face.y < input.window.size.height / 2.0 {
            let below = badge
                .filter(|&(top, _)| top > face.y)
                .map_or(0.0, |(_, bottom)| bottom + space::S);
            let y = (face.y + rim).max(below);
            Anchor::Point(Vec2::new(face.x, y), Vec2::new(0.5, 0.0))
        } else {
            let above = badge
                .filter(|&(_, bottom)| bottom < face.y)
                .map_or(f32::INFINITY, |(top, _)| top - space::S);
            let y = (face.y - rim).min(above);
            Anchor::Point(Vec2::new(face.x, y), Vec2::new(0.5, 1.0))
        }
    });
    element
}
