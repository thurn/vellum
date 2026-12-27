//! The part of the "reachable" interface check (docs/vellum-3d.md, "Interface checks") that
//! finds a card hidden in a card chooser. A chooser's fan that scrolls stacks cards at its ends,
//! where they take no press and so are not interactive, and the rest of the check judges only
//! interactive cards. Beside it is the check that every card a chooser holds up is drawn.

use super::checks::{fault, subject};
use super::fault::{Context, Fault, Rule};
use kit_frame::frame::{Frame, Resolved, Role, StateBits, TRAY_CARD_BOX_IDS, TRAY_GRID_IDS};
use kit_scene::hit::{bounds, visible_bounds};
use kit_ui::input::Rect;

/// The gap a chooser keeps beside each card's press target, as a fraction of a card's width: a
/// little more than the layout profiles' trays keep (`gap` over `most`).
const GAP: f32 = 0.07;

/// Hidden in a chooser: no card a prompt holds up that takes no press lies within half a press
/// target of another card of its grid, when the grid is wide enough to show every card with a
/// press target uncovered. A chooser with more cards than that scrolls, and its hidden cards are
/// scrolled to, so it is not judged. A row may also hold a card back, which
/// has no box: the grid's `count` then says how many things lie in the row. The boxes of a grid lie where its
/// cards come to rest, so cards still on their way to it are judged too.
#[must_use]
pub fn hidden_in_chooser(frame: &Frame, context: &Context) -> Vec<Fault> {
    let target = context.checks.target_points;
    let mut faults = Vec::new();
    for (index, grid) in frame.resolved.iter().enumerate() {
        if !(TRAY_GRID_IDS..TRAY_CARD_BOX_IDS).contains(&grid.id.0) {
            continue;
        }
        let cards = || boxes(frame, index as u32);
        let widest = cards().map(|(_, rect)| rect.width).fold(0.0, f32::max);
        let places = (grid.count as usize).max(cards().count());
        let steps = places.saturating_sub(1) as f32;
        if widest + steps * (target + GAP * widest) > grid_width(grid) {
            continue;
        }
        for (at, rect) in cards() {
            let Some(card) = card_in(frame, at) else {
                continue;
            };
            if frame.resolved[card as usize].interactive {
                continue;
            }
            // Of two cards at one place, the one that takes a press is the one that shows.
            let over = cards().find(|&(other, near)| {
                other != at
                    && (near.x - rect.x).abs() < target / 2.0
                    && (near.y - rect.y).abs() < target / 2.0
                    && card_in(frame, other)
                        .is_some_and(|other| frame.resolved[other as usize].interactive)
            });
            if let Some(over) = over.and_then(|(over, _)| card_in(frame, over)) {
                let subjects = vec![subject(frame, card), subject(frame, over)];
                let message = format!(
                    "{} is hidden under {} in a chooser with room to show every card",
                    subjects[0].describe(),
                    subjects[1].describe()
                );
                faults.push(fault(Rule::Reachable, context, message, subjects));
            }
        }
    }
    faults
}

/// Empty box: each card box on the window of a prompt's tray grid has its card drawn, unless
/// another drawn card of that grid covers the box (a card buried in a scrolling fan's end stack is
/// left undrawn at rest while the stack's top card covers its place), or the tray is moving and
/// the box is partially clipped by its grid's viewport (while moving, `tray_clip` clips cards
/// whose resting box does not fit wholly inside the viewport until they enter it). A box stands
/// where the prompt holds a card up, so an uncovered one with no card asks about something the
/// player can't see, as an offer to cast a copy created outside the game did.
#[must_use]
pub fn empty_boxes(frame: &Frame, context: &Context) -> Vec<Fault> {
    let mut faults = Vec::new();
    for (index, grid) in frame.resolved.iter().enumerate() {
        if !(TRAY_GRID_IDS..TRAY_CARD_BOX_IDS).contains(&grid.id.0) {
            continue;
        }
        let cards = || boxes(frame, index as u32);
        let moving = cards().any(|(at, _)| {
            card_in(frame, at)
                .is_some_and(|card| frame.resolved[card as usize].state.has(StateBits::MOVING))
        });
        for (at, rect) in cards() {
            let element = &frame.resolved[at as usize];
            if visible_bounds(element).is_none() || card_in(frame, at).is_some() {
                continue;
            }
            if moving
                && element
                    .clip
                    .is_some_and(|clip| !clip.encloses(rect, Rect::ROUNDING))
            {
                continue;
            }
            let covered = cards().any(|(other, over)| {
                other != at && card_in(frame, other).is_some() && over.encloses(rect, 1.0)
            });
            if covered {
                continue;
            }
            let empty = subject(frame, at);
            let message = format!("{} holds up a card that is not drawn", empty.describe());
            faults.push(fault(Rule::Drawn, context, message, vec![empty]));
        }
    }
    faults
}

fn grid_width(grid: &Resolved) -> f32 {
    bounds(grid).width
}

/// The card boxes of the tray grid at `grid`, each with its index and its place on the window.
fn boxes(frame: &Frame, grid: u32) -> impl Iterator<Item = (u32, Rect)> + '_ {
    (frame.resolved.iter().enumerate())
        .filter(move |(_, element)| element.parent == grid && element.id.0 >= TRAY_CARD_BOX_IDS)
        .map(|(index, element)| (index as u32, bounds(element)))
}

/// The card drawn in the card box at `index`.
fn card_in(frame: &Frame, index: u32) -> Option<u32> {
    let id = frame.resolved[index as usize]
        .id
        .0
        .checked_sub(TRAY_CARD_BOX_IDS)?;
    (frame.resolved.iter())
        .position(|element| element.id.0 == id && element.role == Role::Card)
        .map(|at| at as u32)
}
