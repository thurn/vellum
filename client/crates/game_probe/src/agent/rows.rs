//! Checks that the cards of a battlefield row stand apart unless the row overlaps them on
//! purpose, and that a row hides cards only when it has no room to show them.

use game_hud::hud::players::orb_name;
use game_table::table::labels::OVERLAPPED;
use game_table::table::{Place, ROWS, Scroller, Table, row_slots, tucked_cards};
use glam::Vec2;
use kit_base::data::profiles::SizeClass;
use kit_frame::frame::{ElementId, Frame, Role, StateBits};
use kit_probe::agent::{Context, Fault, Rule, Subject, tree::locator_of};
use kit_scene::hit::bounds;
use kit_ui::input::Rect;
use vellum_protocol::PlayerView;
use vellum_protocol::protocol::{ObjectId, RowName, Side, ZoneName};

/// How far, in logical points, two cards' outlines may run into each other before they count
/// as overlapping. It allows for rounding where two cards meet edge to edge.
const SLACK: f32 = 1.0;

/// About how far, in logical points, a phone's rows stay from the screen's edges, and two cards
/// of a row from each other.
const MARGIN: f32 = 8.0;
const GAP: f32 = 4.0;

/// The cards of battlefield rows that the row lays out side by side: visible, at rest, not
/// shown in a box or raised to be read away from the row, and not marked as overlapped on
/// purpose (`OVERLAPPED`: a copy behind a pile's top card, a card tucked under its host, a row
/// so crowded that its cards overlap at their least size, a card on its way along a script's
/// track, or an untapped permanent turned in place by a paying mark).
pub(super) fn row_cards(frame: &Frame) -> impl Iterator<Item = u32> + '_ {
    (0..frame.resolved.len() as u32).filter(|&index| {
        let element = &frame.resolved[index as usize];
        element.role == Role::Card
            && element.opacity > 0.0
            && !element.state.has(OVERLAPPED)
            && !element.state.has(StateBits::HOVERED)
            && !element.state.has(StateBits::SHOWN)
            && !element.state.has(StateBits::RAISED)
            && is_row(element.place.label())
    })
}

/// Whether `label` names a battlefield row, such as `battlefield.yours.lands`.
fn is_row(label: &str) -> bool {
    label.starts_with("battlefield.") && label.matches('.').count() == 2
}

/// Row overlap: no two cards of one battlefield row overlap where they are seen, unless the
/// row marks one of them as overlapped on purpose. A crowded row shrinks its cards, down to
/// its least size, so that each stands apart with a gap, before it lays one over another.
/// On a phone, the viewer's lands also stand clear of the life orb.
/// Judged only on a frame where nothing moves, since a card passing along its row covers its
/// neighbours for a moment.
#[must_use]
pub fn row_overlaps(frame: &Frame, context: &Context) -> Vec<Fault> {
    if moves(frame) {
        return Vec::new();
    }
    let cards: Vec<u32> = row_cards(frame).collect();
    let mut faults = Vec::new();
    if context.size_class == SizeClass::Compact
        && let Some(orb) = frame.resolved.iter().find(|element| {
            element.role == Role::Region
                && element.opacity > 0.0
                && frame.name(element.name) == orb_name(Side::YOU)
        })
    {
        for &index in &cards {
            let land = &frame.resolved[index as usize];
            if land.place.label() == "battlefield.yours.lands"
                && penetration(&land.corners, &orb.corners) > SLACK
            {
                let land = Subject {
                    locator: locator_of(frame, index),
                    rect: bounds(land),
                };
                faults.push(Fault {
                    rule: Rule::RowOverlap,
                    message: format!("{} overlaps the viewer's life orb", land.describe()),
                    elements: vec![
                        land,
                        Subject {
                            locator: format!("region \"{}\"", orb_name(Side::YOU)),
                            rect: bounds(orb),
                        },
                    ],
                    at: context.at,
                });
            }
        }
    }
    for (at, &first) in cards.iter().enumerate() {
        let a = &frame.resolved[first as usize];
        for &second in &cards[at + 1..] {
            let b = &frame.resolved[second as usize];
            if a.place.label() != b.place.label() || penetration(&a.corners, &b.corners) <= SLACK {
                continue;
            }
            let [a, b] = [first, second].map(|index| Subject {
                locator: locator_of(frame, index),
                rect: bounds(&frame.resolved[index as usize]),
            });
            faults.push(Fault {
                rule: Rule::RowOverlap,
                message: format!("{} overlaps {} in its row", a.describe(), b.describe()),
                elements: vec![a, b],
                at: context.at,
            });
        }
    }
    faults
}

/// Hidden with room: a battlefield row that leaves cards out of view, by scrolling them
/// past an end or by collapsing into one pile, has no room beside its shown cards for them. A
/// row that scrolls must have less room than one more card as large as those it shows takes. A
/// collapsed row must have less than all its cards take side by side at the least size a finger
/// can press. An upright phone's rows may use the whole width of the screen that nothing else
/// stands on, so there the check does not trust the row's own limits, which can be the fault.
/// The landscape and desktop layouts reserve room for the piles and the prompt's buttons, so
/// there the row's limits are its room.
///
/// Cards tucked under a shown card, such as those Knowledge Pool exiled, take up room beside it. A
/// hidden card with cards tucked under it needs a strip for each of them as well as its own room.
///
/// A pile that holds a card tucked under another is not judged: such a row also collapses when
/// its cards would leave one of them too little uncovered to press, however wide the room.
///
/// The hidden cards of a row that scrolls are not in the frame, so this reads the row's window
/// from the table that drew `frame`, and what lies under what from the view it shows. Judged
/// only on a frame where nothing moves.
#[must_use]
pub fn hidden_with_room(
    frame: &Frame,
    (table, view): (&Table, Option<&PlayerView>),
    context: &Context,
) -> Vec<Fault> {
    let Some(view) = view else {
        return Vec::new();
    };
    let holds_tucked = |side, row| {
        (row_slots(view, side, row).into_iter())
            .any(|slot| tucked_cards(view, slot).next().is_some())
    };
    let sides = (0..table.seats()).filter_map(|seat| u8::try_from(seat).ok().map(Side::new));
    let hiding: Vec<_> = sides
        .flat_map(|side| ROWS.map(|row| (side, row)))
        .filter_map(|(side, row)| {
            let window = table.row_window(Scroller::Row(side, row));
            let hidden = window.before() + window.after();
            let collapsed = table.rows().collapsed(side, row).is_some() && !holds_tucked(side, row);
            (hidden > 0 || collapsed).then_some((side, row, hidden))
        })
        .collect();
    if hiding.is_empty() || moves(frame) {
        return Vec::new();
    }
    let mut faults = Vec::new();
    for (side, row, hidden) in hiding {
        let place = Place::Card {
            zone: ZoneName::Battlefield,
            side,
            row: Some(row),
        };
        let in_row = |index: &u32| {
            let element = &frame.resolved[*index as usize];
            element.role == Role::Card
                && element.opacity > 0.0
                && !element.state.has(StateBits::SHOWN)
                && element.place.label() == place.label()
        };
        let cards: Vec<u32> = (0..frame.resolved.len() as u32).filter(in_row).collect();
        let Some(&first) = cards.first() else {
            continue;
        };
        // While a script plays, the table can hold a row at rest as a pile that the frame still
        // shows card by card.
        let apart = |&&index: &&u32| !frame.resolved[index as usize].state.has(OVERLAPPED);
        if hidden == 0 && cards.iter().filter(apart).count() > 1 {
            continue;
        }
        let outline = |index: u32| bounds(&frame.resolved[index as usize]);
        let standing: Vec<u32> = (cards.iter().copied())
            .chain(tucked_in_row(frame, place.label()))
            .collect();
        let shown = standing.iter().fold(outline(first), |all, &index| {
            let next = outline(index);
            let (x, y) = (all.x.min(next.x), all.y.min(next.y));
            Rect {
                x,
                y,
                width: all.right().max(next.right()) - x,
                height: all.bottom().max(next.bottom()) - y,
            }
        });
        let upright =
            context.size_class == SizeClass::Compact && context.size.width <= context.size.height;
        let limits = if upright {
            open_edges(frame, shown, context, &standing)
        } else {
            table.row_edges(side, row)
        };
        let free = (shown.x - limits[0]).max(0.0) + (limits[1] - shown.right()).max(0.0);
        // A tapped card lies on its side, so the longer side is the most room a card takes.
        let longest = |rect: Rect| rect.width.max(rect.height);
        let needed = if hidden > 0 {
            cards
                .iter()
                .map(|&card| longest(outline(card)))
                .fold(0.0, f32::max)
                + context.checks.target_points * hidden_tucks(frame, view, (side, row)) as f32
        } else {
            // Cards that leave during a script are gone from the frame before the row at rest,
            // which is still laid out for them.
            let piled = cards.len().max(row_slots(view, side, row).len());
            let ratio = longest(outline(first)) / outline(first).width.min(outline(first).height);
            (context.checks.target_points * ratio + GAP) * (piled - 1) as f32
        };
        if needed <= 0.0 || free < needed {
            continue;
        }
        let covered = if hidden > 0 { hidden } else { cards.len() - 1 };
        faults.push(Fault {
            rule: Rule::RowOverlap,
            message: format!(
                "{} hides {covered} cards beside {free:.0} points of free room",
                place.label()
            ),
            elements: vec![Subject {
                locator: locator_of(frame, first),
                rect: outline(first),
            }],
            at: context.at,
        });
    }
    faults
}

/// The cards drawn under a card of the battlefield row `label`, which lie in another zone, such as
/// the cards Knowledge Pool exiled.
fn tucked_in_row<'a>(frame: &'a Frame, label: &'a str) -> impl Iterator<Item = u32> + 'a {
    let row = label.trim_start_matches("battlefield");
    (0..frame.resolved.len() as u32).filter(move |&index| {
        let element = &frame.resolved[index as usize];
        let place = element.place.label();
        element.role == Role::Card
            && element.opacity > 0.0
            && !element.state.has(StateBits::SHOWN)
            && place != label
            && place.ends_with(row)
    })
}

/// The fewest cards tucked under one of the row's permanents that `frame` does not draw, 0 when
/// one of them has none.
fn hidden_tucks(frame: &Frame, view: &PlayerView, (side, row): (Side, RowName)) -> usize {
    let slots = row_slots(view, side, row);
    let under: Vec<_> = (slots.iter())
        .flat_map(|&host| tucked_cards(view, host).map(|card| card.slot))
        .collect();
    let drawn = |slot: ObjectId| {
        (frame.resolved.iter()).any(|element| {
            element.role == Role::Card
                && element.id == ElementId(u32::from(slot.0))
                && element.opacity > 0.0
        })
    };
    (slots.iter())
        .filter(|slot| !under.contains(slot) && !drawn(**slot))
        .map(|&host| tucked_cards(view, host).count())
        .min()
        .unwrap_or(0)
}

/// The nearest edges left and right of `shown`, the box around the shown `cards` of a row: of
/// another card, a pile, a control or a region of the HUD level with it, or of the safe area.
fn open_edges(frame: &Frame, shown: Rect, context: &Context, cards: &[u32]) -> [f32; 2] {
    let mut edges = [
        context.safe_area.left + MARGIN,
        context.size.width - context.safe_area.right - MARGIN,
    ];
    for (index, element) in frame.resolved.iter().enumerate() {
        let stands =
            element.interactive || matches!(element.role, Role::Card | Role::Pile | Role::Region);
        if !stands || element.opacity <= 0.0 || cards.contains(&(index as u32)) {
            continue;
        }
        let other = bounds(element);
        let level = other.y < shown.bottom() && other.bottom() > shown.y;
        if other.width <= 0.0 || !level {
            continue;
        }
        if other.centre().x < shown.centre().x {
            edges[0] = edges[0].max(other.right());
        } else {
            edges[1] = edges[1].min(other.x);
        }
    }
    edges
}

/// Whether any element of `frame` is on its way somewhere or held by the pointer.
fn moves(frame: &Frame) -> bool {
    (frame.resolved.iter())
        .any(|element| element.state.has(StateBits::MOVING) || element.state.has(StateBits::HELD))
}

/// How far two convex outlines run into each other: the least depth along any edge's normal,
/// 0 when some edge separates them.
fn penetration(a: &[Vec2; 4], b: &[Vec2; 4]) -> f32 {
    let mut least = f32::INFINITY;
    for quad in [a, b] {
        for index in 0..4 {
            let edge = quad[(index + 1) % 4] - quad[index];
            let Some(normal) = Vec2::new(-edge.y, edge.x).try_normalize() else {
                continue;
            };
            let span = |corners: &[Vec2; 4]| {
                corners
                    .iter()
                    .map(|corner| corner.dot(normal))
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), value| {
                        (low.min(value), high.max(value))
                    })
            };
            let ((a_low, a_high), (b_low, b_high)) = (span(a), span(b));
            least = least.min((a_high.min(b_high) - a_low.max(b_low)).max(0.0));
        }
    }
    least
}
