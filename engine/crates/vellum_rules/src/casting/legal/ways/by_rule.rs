//! The spells that a rule change lets a player cast without paying their mana costs, as Omniscience
//! does.
//!
//! Implements: none. Reads the rule changes in force for the casting permissions of its parent module.

use vellum_card::{Governed, When};

use super::super::{cast_condition_holds, copies};
use crate::bitboard::Bitboard;
use crate::card::Face;
use crate::casting::costs::From;
use crate::continuous::{rule_change, spell_cost};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State, Zone};
use crate::table::{Capability, GameTable};

/// Whether a rule change in force for `player` lets them cast `face` of the card in `slot`
/// from where it is without paying its mana cost, as Omniscience's "You may cast spells from
/// your hand without paying their mana costs." does: the filter reads the spell's own
/// characteristics, and "your hand" is the player's own. Out of line: only a game with such a
/// rule comes here ([`super::Ways::may_be_free`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn free_by_rule<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    free_by_rule_mode::<L, false>(s, t, player, slot, face)
}

/// Whether an applicable rule gives both the free cost and permission to cast as an instant.
#[cold]
#[inline(never)]
pub(in crate::casting) fn free_as_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    t.can(Capability::AlternativeCostRule) && free_by_rule_mode::<L, true>(s, t, player, slot, face)
}

/// The cards of `cards` with a face that a free alternative cost lets `player` cast now although
/// its own timing does not. Which rule changes can do so is the same for every card, and in
/// most decisions there is none, so they are found before any card is read.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(in crate::casting) fn free_at_instant_speed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let rules = free_rules::<L, true>(s, t, player);
    if rules.is_empty() {
        return Bitboard::EMPTY;
    }
    cards.filter(|slot| {
        copies::castable_def(s, t, slot, From::Priority).is_some_and(|def| {
            def.face_ixs().any(|f| {
                let face = def.face(f);
                face.playable()
                    && free_under(s, t, player, slot, face, rules)
                    && cast_condition_holds(s, t, player, slot, face)
            })
        })
    })
}

fn free_by_rule_mode<L: Layout, const AS_INSTANT: bool>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    let rules = free_rules::<L, AS_INSTANT>(s, t, player);
    !rules.is_empty() && free_under(s, t, player, slot, face, rules)
}

/// Whether a rule change in force lets `player` cast some spell free, now or at another time.
/// Where this is false, [`free_by_rule`] accepts no card.
#[inline]
pub(in crate::casting) fn any_free_rule<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    !(s.rules_for(player))
        .common(t.rules_of(RuleKind::AlternativeCost))
        .is_empty()
}

/// The rule changes in force that let `player` cast some spell free now, whatever the spell:
/// with `AS_INSTANT`, only those that also let it be cast as an instant.
#[inline]
fn free_rules<L: Layout, const AS_INSTANT: bool>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Rules {
    let in_force = s
        .rules_for(player)
        .common(t.rules_of(RuleKind::AlternativeCost));
    in_force.iter().fold(in_force, |kept, id| {
        let rule = t.rule(id);
        let Governed::AlternativeCost { nth, own_turn, .. } = rule.what else {
            unreachable!("a rule of kind AlternativeCost");
        };
        let applies = (!AS_INSTANT || rule.when == When::AsInstant)
            && (!own_turn || s.turn().active() == player)
            && (nth.is_none() || spell_cost::would_be_the_nth(s, t, id, player));
        if applies {
            kept
        } else {
            kept.without(Rules::NONE.with(id))
        }
    })
}

/// Whether one of `rules`, which [`free_rules`] found, lets `player` cast `face` of the card in
/// `slot` from where it is.
#[expect(
    clippy::inline_always,
    reason = "[`free_at_instant_speed`] asks it of every card in hand at every priority, and with \
              three callers the compiler called it out of line"
)]
#[inline(always)]
fn free_under<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    rules: Rules,
) -> bool {
    let object = s.object(slot);
    let zone = object.zone();
    if zone == Zone::Hand && object.owner() != Some(player) {
        return free_from_their_hand(s, t, player, (slot, face), rules);
    }
    // A loop, as the compiler called the closure of `any` out of line.
    for id in rules.iter() {
        let Governed::AlternativeCost { spells, from, .. } = &t.rule(id).what else {
            unreachable!("a rule of kind AlternativeCost");
        };
        if from.is_none_or(|from| from == zone)
            && rule_change::accepts_free(s, t, player, (id, spells), (slot, face))
        {
            return true;
        }
    }
    false
}

/// [`free_under`] for a card in another player's hand: a rule about spells cast "from your hand"
/// does not cover it, and one that names no zone does.
#[cold]
#[inline(never)]
fn free_from_their_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face): (L::Slot, &Face),
    rules: Rules,
) -> bool {
    rules.iter().any(|id| {
        let Governed::AlternativeCost { spells, from, .. } = &t.rule(id).what else {
            unreachable!("a rule of kind AlternativeCost");
        };
        from.is_none() && rule_change::accepts_free(s, t, player, (id, spells), (slot, face))
    })
}
