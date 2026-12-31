//! Checks that visible, named game cards have their own faces, and that a pile that holds cards
//! shows a card on top, and that a card out of its pile wears its own badges.

use std::collections::BTreeMap;

use game_table::table::labels::{ABILITY_ROLE, LOADING};
use glam::{Vec2, Vec3};
use kit_frame::frame::picking::Area;
use kit_frame::frame::{Frame, Material, PaintBand, Role, StateBits};
use kit_probe::agent::{Context, Fault, Judged, Rule, Subject, tree::locator_of};
use kit_scene::hit::{bounds, visible_bounds};

/// Named face-up cards and abilities on the stack. The trigger ordering prompt also
/// uses the ability role for controls that can show words alone.
pub(super) fn face_up(frame: &Frame) -> impl Iterator<Item = u32> + '_ {
    (0..frame.resolved.len() as u32).filter(|&index| {
        let element = &frame.resolved[index as usize];
        (element.role == Role::Card
            || (element.role == ABILITY_ROLE && element.place.label() == "stack"))
            && element.opacity > 0.0
            && !element.state.has(StateBits::FACE_DOWN)
            && !frame.name(element.name).is_empty()
    })
}

/// The piles that hold more cards than the top two that are drawn as cards (`lay_pile` in
/// `game_table`). A pile writes its element only while it has a top card, and its `count` is
/// how many cards it holds.
pub(super) fn piles(frame: &Frame) -> impl Iterator<Item = u32> + '_ {
    (0..frame.resolved.len() as u32).filter(|&index| {
        let element = &frame.resolved[index as usize];
        element.role == Role::Pile && element.count > 2
    })
}

/// Whether some visible card covers the middle of the pile at `pile`. Without one the pile shows
/// the dark rims of the cards beneath its top two with nothing on them, a black card where its
/// top card should be, or nothing at all on the phone, which draws no rims. The card need not
/// be the pile's own: a card on its way out of the pile still covers it.
fn shows_a_top_card(frame: &Frame, pile: u32) -> bool {
    let area = bounds(&frame.resolved[pile as usize]);
    let middle = (area.x + area.width / 2.0, area.y + area.height / 2.0);
    frame.resolved.iter().any(|card| {
        let at = bounds(card);
        card.role == Role::Card
            && card.opacity > 0.0
            && (at.x..=at.right()).contains(&middle.0)
            && (at.y..=at.bottom()).contains(&middle.1)
    })
}

/// Whether a card with these corners is seen from its side, as one is for a frame or two while it
/// turns face down: too thin for anything on it to be read, and drawn without its numbers.
fn is_edge_on([a, b, c, d]: [Vec2; 4]) -> bool {
    /// The area of a card over the square of its longest side below which it shows only an edge.
    /// It is 0.72 for a card that faces the viewer.
    const THIN: f32 = 0.06;
    let longest = [b - a, c - b, d - c, a - d]
        .into_iter()
        .map(Vec2::length_squared)
        .fold(0.0, f32::max);
    // Perspective shears a card on its edge, so its short sides are no measure of its width.
    let area = (c - a).perp_dot(d - b).abs() / 2.0;
    area < longest * THIN
}

/// Whether a number is drawn in the box at the right of the foot of the card at `index`, where
/// its power and toughness, loyalty or defense is. The count of a pile's cards is at the top, and
/// a Class's level discs come down from there past the middle of the card.
fn wears_its_numbers(frame: &Frame, index: u32) -> bool {
    let Some(pose) = frame.resolved[index as usize].pose else {
        return false;
    };
    let on_card = pose.transform().inverse();
    // The foot is the lowest quarter of the card, whose middle is 0.
    let foot = -frame.card.y / 4.0;
    (frame.draws.iter().zip(&frame.owners)).any(|(draw, &owner)| {
        let [_, _, _, x, _, _, _, y, _, _, _, z] = draw.model;
        let at = on_card.transform_point3(Vec3::new(x, y, z));
        owner == index
            && draw.material == Material::Glyph as u8
            && draw.tint[3] > 0
            && at.x > 0.0
            && at.y < foot
    })
}

/// Checks that a copy drawn apart from its pile wears its power and toughness when the pile's top card does.
/// Copies in a pile share the badges of its top card, so a copy that leaves it bare, as an
/// attacker does when it strikes, shows the power and toughness printed on its face and not
/// the ones it has. A copy is apart once no other card is painted over its middle.
/// Requires `Frame::owners` (filled when `Frame::looking` is on).
#[must_use]
pub fn bare_copies(frame: &Frame, context: &Context) -> Vec<Fault> {
    if frame.owners.len() != frame.draws.len() {
        return Vec::new();
    }
    let shown = |index: u32| {
        let card = &frame.resolved[index as usize];
        card.opacity > context.audit.transparent
            && !card.state.has(StateBits::SHOWN)
            && card.place.label().starts_with("battlefield.")
    };
    let cards: Vec<u32> = face_up(frame).filter(|&index| shown(index)).collect();
    let mut faults = Vec::new();
    for &index in &cards {
        let copy = &frame.resolved[index as usize];
        if copy.count != 0 {
            continue;
        }
        let middle = (copy.corners[0] + copy.corners[2]) / 2.0;
        let covered = (cards.iter()).any(|&other| {
            let card = &frame.resolved[other as usize];
            other != index
                && PaintBand::of(card) >= PaintBand::of(copy)
                && Area::Quad(card.corners, card.clip).contains(middle)
        });
        let top = cards.iter().copied().find(|&other| {
            let card = &frame.resolved[other as usize];
            card.count > 0
                && card.place == copy.place
                && frame.name(card.name) == frame.name(copy.name)
        });
        if covered
            || is_edge_on(copy.corners)
            || wears_its_numbers(frame, index)
            || !top.is_some_and(|top| wears_its_numbers(frame, top))
        {
            continue;
        }
        let subject = Subject {
            locator: locator_of(frame, index),
            rect: bounds(copy),
        };
        faults.push(Fault {
            rule: Rule::BlankCard,
            message: format!(
                "{} is apart from its pile without the power and toughness its pile's top card wears",
                subject.describe()
            ),
            elements: vec![subject],
            at: context.at,
        });
    }
    faults
}

/// Checks for cards drawn face up with no face of their own, and for piles that hold cards but
/// show none on top.
#[must_use]
pub fn blank_cards(frame: &Frame, context: &Context) -> Vec<Fault> {
    let fault = |index: u32, what: &str| {
        let subject = Subject {
            locator: locator_of(frame, index),
            rect: bounds(&frame.resolved[index as usize]),
        };
        let message = format!("{} {what}", subject.describe());
        Fault {
            rule: Rule::BlankCard,
            elements: vec![subject],
            at: context.at,
            message,
        }
    };
    // A card whose scan is still loading says so with its shimmer (`table::loading`).
    let faceless = face_up(frame)
        .filter(|&index| {
            let card = &frame.resolved[index as usize];
            card.face.is_none() && !card.state.has(LOADING)
        })
        .map(|index| fault(index, "is drawn face up with no face of its own"));
    let bare = piles(frame)
        // An Attraction deck lists no cards, so its own element draws the back on top.
        .filter(|&index| {
            let pile = &frame.resolved[index as usize];
            !pile.state.has(StateBits::FACE_DOWN) && !shows_a_top_card(frame, index)
        })
        .map(|index| fault(index, "holds cards but no card is drawn on top of it"));
    faceless.chain(bare).collect()
}

/// Tracks visible, face-up, named cards that have already rendered a face layer (`Resolved::face`)
/// across frames, and flags a [`Rule::BlankCard`] fault if any such card later reverts to a
/// placeholder (`face: None`), even when `LOADING` is set.
///
/// Intentionally hidden cards (`FACE_DOWN` or unnamed) and cards still waiting for their first
/// face (`face: None` before any `face: Some(_)` was drawn for that `(id, name)`) are allowed.
/// A face name change on the same slot (such as a transform, flip or copy) resets that slot's
/// expectation until the new face renders.
#[derive(Default)]
pub struct FaceRetention {
    seen: BTreeMap<u32, String>,
}

impl FaceRetention {
    /// Clears remembered faces, e.g. when a new game starts in the same session.
    pub fn reset(&mut self) {
        self.seen.clear();
    }

    /// Whether any visible card has rendered a face yet.
    #[must_use]
    pub fn has_seen(&self) -> bool {
        !self.seen.is_empty()
    }

    /// Checks every visible, face-up, named card in `frame` against the faces already drawn on
    /// earlier frames, recording newly landed faces and reporting any regression to a placeholder
    /// as [`Rule::BlankCard`].
    pub fn check(
        &mut self,
        frame: &Frame,
        context: &Context,
        tally: &mut Judged,
        faults: &mut Vec<Fault>,
    ) {
        let mut compared = 0;
        for index in face_up(frame) {
            let card = &frame.resolved[index as usize];
            let name = frame.name(card.name);
            if card.face.is_some() {
                match self.seen.get_mut(&card.id.0) {
                    Some(previous) if previous == name => {
                        compared += 1;
                    }
                    Some(previous) => {
                        previous.clear();
                        previous.push_str(name);
                    }
                    None => {
                        self.seen.insert(card.id.0, name.to_owned());
                    }
                }
            } else if self.seen.get(&card.id.0).map(String::as_str) == Some(name) {
                compared += 1;
                let subject = Subject {
                    locator: locator_of(frame, index),
                    rect: bounds(card),
                };
                faults.push(Fault {
                    rule: Rule::BlankCard,
                    message: format!(
                        "{} lost its face and reverted to a placeholder",
                        subject.describe()
                    ),
                    elements: vec![subject],
                    at: context.at,
                });
            }
        }
        tally.add(Rule::BlankCard, compared);
    }
}

/// The opening chooser presents whole cards. The regular on-screen check allows a partly
/// visible hand card as long as the player can reach it.
pub(super) fn opening_cards_on_screen(frame: &Frame, context: &Context) -> Vec<Fault> {
    let left = context.safe_area.left;
    let right = context.size.width - context.safe_area.right;
    let in_motion = StateBits::MOVING | StateBits::HELD | StateBits::RAISED;
    face_up(frame)
        .filter_map(|index| {
            let card = &frame.resolved[index as usize];
            if card.place.label() != "hand.yours"
                || !card.state.has(StateBits::SHOWN)
                || card.state.0 & in_motion != 0
            {
                return None;
            }
            let rect = visible_bounds(card)?;
            // Allow half a logical point for rounding where the outline meets the edge.
            if rect.x >= left - 0.5 && rect.right() <= right + 0.5 {
                return None;
            }
            let subject = Subject {
                locator: locator_of(frame, index),
                rect,
            };
            Some(Fault {
                rule: Rule::OnScreen,
                message: format!(
                    "{} extends past the opening's safe width",
                    subject.describe()
                ),
                elements: vec![subject],
                at: context.at,
            })
        })
        .collect()
}
