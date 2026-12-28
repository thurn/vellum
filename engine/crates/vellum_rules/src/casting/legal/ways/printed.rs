//! The ways to cast a card from a graveyard that the card itself prints: its casting options
//! and its own permissions.
//!
//! Implements: none. Reads what a card prints for the casting permissions of its parent module.

use super::{granted, graveyard};
use crate::bitboard::Bitboard;
use crate::card::{CastingOption, CostKeyword, Face, FaceIx, ManaCost};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

/// Whether a face of the card in `slot` prints a way to cast it from a graveyard for one of its
/// casting options, and whether one prints a permission to cast it from there. An option's own
/// condition is not read here ([`option_meets_condition`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads printed permissions on each playable face"
)]
pub(super) fn printed_graveyard_ways<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> (bool, bool) {
    if s.lost_abilities_in_graveyard(t, slot) {
        return (false, false);
    }
    let Some(def) = s.card_def(t, slot) else {
        return (false, false);
    };
    let mut cost = false;
    let mut self_cast = false;
    for face in def.face_ixs().map(|f| def.face(f)).filter(|f| f.playable()) {
        // A permission to cast the card from a graveyard using one of its options is that
        // option's own way to cast it from there, as a printed flashback cost is.
        cost |= face.casting.iter().any(|cost| cost.from_graveyard())
            || (face.abilities.iter()).any(|a| {
                a.self_cast_using()
                    .is_some_and(|(zone, _)| zone == Zone::Graveyard)
            });
        self_cast |= face
            .abilities
            .iter()
            .any(|ability| ability.self_cast_zone() == Some(Zone::Graveyard));
    }
    (cost, self_cast)
}

/// Whether a way to cast the card in `slot` from a graveyard for one of its printed casting
/// options is open to `player`: one whose keyword has no condition, or has one that holds, such
/// as mayhem's "as long as you discarded this card this turn" (see CR 702.187b), and a permission
/// whose condition holds. Out of line: only a game with [`Capability::Mayhem`] or
/// [`Capability::ConditionalGraveyardCasts`] has a graveyard option with a condition.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads printed options on each playable face"
)]
fn option_meets_condition<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    let holds = |condition| crate::interpret::holds_for(s, t, slot, player, condition);
    s.card_def(t, slot).is_some_and(|def| {
        (def.face_ixs().map(|f| def.face(f)))
            .filter(|face| face.playable())
            .any(|face| {
                face.casting.iter().any(|cost| {
                    cost.from_graveyard()
                        && if let Some(keyword) = cost.cost_keyword() {
                            keyword.condition().is_none_or(holds)
                        } else {
                            cost.stated_condition().is_none_or(holds)
                        }
                }) || face.abilities.iter().any(|a| {
                    a.self_cast_using()
                        .is_some_and(|(zone, _)| zone == Zone::Graveyard)
                })
            })
    })
}

/// Uses a face's printed graveyard permission before falling back to a permanent's permission.
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn use_self_graveyard_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    if !t.can(Capability::GraveyardCasts) || s.lost_abilities_in_graveyard(t, slot) {
        return false;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    let Some(ability) = self_graveyard_permission(s, t, player, slot, face) else {
        return false;
    };
    if cfg!(debug_assertions) {
        crate::coverage::hit(ability);
    }
    true
}

/// The face's permission to cast its own card from this graveyard. See [CR 113.6b]:
/// "An ability that states which zones it functions in functions only from those zones."
/// "Max speed — You may cast this card from your graveyard" is there only at speed 4 (see
/// [CR 702.178a]): "“Max speed — [Ability]” means “As long as your speed is 4, this object has
/// ‘[Ability].’”"
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
/// [CR 702.178a]: https://yawgatog.com/resources/magic-rules/#R702178a
pub(super) fn self_graveyard_permission<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &'a Face,
) -> Option<&'a vellum_card::Ability> {
    face.abilities.iter().find(|ability| {
        ability.self_cast_zone() == Some(Zone::Graveyard)
            && (!t.can(Capability::DesignatedAbilities)
                || crate::objects::designation::available(s, t, slot, ability))
            && ability
                .condition()
                .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
    })
}

/// The cards in `player`'s graveyard that they may cast now for an option or under a permission
/// that the card itself prints, whatever the timing and the costs.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the card could cast"
)]
pub(super) fn printed_graveyard_sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let conditional = t.can_either(Capability::Mayhem, Capability::ConditionalGraveyardCasts);
    rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        let (cost, self_cast) = printed_graveyard_ways(s, t, slot);
        cost && (!conditional || option_meets_condition(s, t, player, slot))
            || self_cast
                && s.card_def(t, slot).is_some_and(|def| {
                    def.face_ixs().map(|f| def.face(f)).any(|face| {
                        face.playable()
                            && self_graveyard_permission(s, t, player, slot, face).is_some()
                    })
                })
    })
}

/// Whether the card in `slot` of `player`'s graveyard has a half with aftermath and nothing lets
/// them cast its other half from there, so that the half with aftermath is all they could cast
/// (see [CR 702.127a]): "You may cast this half of this split card from your graveyard". A
/// permission, a granted keyword such as flashback, or an effect that lets them cast such spells
/// from a graveyard reaches the other half too.
///
/// [CR 702.127a]: https://yawgatog.com/resources/magic-rules/#R702127a
#[allow(
    clippy::disallowed_methods,
    reason = "reads both halves of the split card"
)]
pub fn only_aftermath_from_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    if !t.can(Capability::GraveyardCasts) || s.lost_abilities_in_graveyard(t, slot) {
        return false;
    }
    let Some(def) = s.card_def(t, slot) else {
        return false;
    };
    let faces = || def.face_ixs().map(|f| def.face(f));
    if !faces().any(Face::is_aftermath_half) {
        return false;
    }
    let permitted = (s.cast_permissions())
        .any(|p| rule_change::may_use(s, t, player, &p) && p.card.slot == slot);
    let granted = s.reaches_elsewhere() && granted::sources(s, t, player).contains(slot);
    let allowed = t.can(Capability::CastsFromGraveyard)
        && graveyard::sources(s, t, player).contains(slot)
        && faces()
            .filter(|face| face.playable() && !face.is_aftermath_half())
            .any(|face| graveyard::allows(s, t, player, slot, face, 0));
    !(permitted || granted || allowed)
}

/// The mana cost of the one way that the card in `slot` prints to cast it from a graveyard, and
/// the face that prints it, when that way is mayhem. When an effect has `granted` it mayhem, the
/// cost is the mana cost of its one face that can be cast so. None when the card prints another
/// way too. Out of line: only a game with [`Capability::Mayhem`] comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads printed options on each playable face"
)]
pub(super) fn only_mayhem<'t, L: Layout>(
    s: &State<L>,
    t: &'t GameTable,
    slot: L::Slot,
    granted: bool,
) -> Option<(&'t Face, ManaCost)> {
    let def = s.card_def(t, slot)?;
    let (by_option, by_itself) = printed_graveyard_ways(s, t, slot);
    if by_itself || granted && by_option {
        return None;
    }
    if granted {
        let mut faces = (def.face_ixs().map(|f| def.face(f)))
            .filter(|face| face.playable() && face.has_mana_cost);
        let face = faces.next()?;
        return faces.next().is_none().then_some((face, face.cost));
    }
    let mut ways = def
        .face_ixs()
        .map(|f| def.face(f))
        .filter(|face| face.playable())
        .flat_map(|face| face.casting.iter().map(move |option| (face, *option)))
        .filter(|(_, option)| option.from_graveyard());
    match (ways.next()?, ways.next()) {
        (
            (
                face,
                CastingOption::Keyed {
                    keyword: CostKeyword::Mayhem,
                    cost,
                },
            ),
            None,
        ) => Some((face, cost)),
        _ => None,
    }
}
