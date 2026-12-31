//! Independent reference for the mana types a permanent could produce.
//!
//! Implements: none. Checks the mana rules against the engine.

use vellum_card::Kinds;

use super::changes::{colored_as, live_mana_changes, replaced_kinds};
use crate::card::{AbilityKind, Amount, CostAction, Words};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Reads the colors of the cards in exile that remember this permanent as their source
/// (see CR 607.2a), independently of the solver's linked-exile query.
pub(super) fn reference_exiled_colors<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    let linked = s
        .in_zone(Zone::Exile)
        .filter(|card| s.memos(card).exiled_with() == Some(slot));
    let (card, _) = s.definition(slot).record(t);
    s.referred_to(t, card, linked)
        .fold(0, |mask, card| mask | s.colors(t, card).0)
}

/// The colors among the permanents `filter` accepts for `controller`, for
/// [`Kinds::ColorsAmong`], sharing no code with `mana::changes::colors_among`.
pub(super) fn reference_colors_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &vellum_card::Filter,
    words: &Words,
) -> u8 {
    let mut colors = 0u8;
    for &slot in s.battlefield() {
        if filter.matches(s, t, slot, controller, words) {
            colors |= s.colors(t, slot).0;
        }
    }
    colors
}

/// What an ability's own `kinds` can be, given whether some order of the replacements leaves them
/// as they are and the colors that other orders make all of its colors.
fn own_after(own: bool, recolored: u8, kinds: u8) -> u8 {
    (0..5)
        .map(|k| 1u8 << k)
        .filter(|color| recolored & color != 0)
        .fold(if own { kinds } else { 0 }, |all, color| {
            all | colored_as(color, kinds)
        })
}

/// Independent least-fixed-point computation of the mana types permanents matching `filter`
/// could produce (see CR 106.7), sharing no code with `mana::changes::could_produce`. `None` where
/// the live changes to mana are beyond the reference.
#[allow(clippy::too_many_lines, reason = "one arm per kind of mana")]
pub(super) fn reference_could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &vellum_card::Filter,
    words: &Words,
) -> Option<u8> {
    let battlefield = s.battlefield();
    let mut kinds = vec![0u8; battlefield.len()];
    let mut live = Vec::new();
    for &slot in battlefield {
        live.push(live_mana_changes(s, t, slot, crate::mana::Paying::NOTHING)?);
    }
    let count = |slot: L::Slot, ability, a: &crate::card::Ability, amount| {
        if let Amount::Fixed(n) = amount {
            n
        } else if crate::table::counted_removal(a).is_some() || amount == Amount::X {
            // How many counters its cost removes, or permanents it taps, is no part of what it could
            // make.
            1
        } else {
            let words = Some(s.ability_words(t, slot, ability));
            crate::interpret::amount_through(s, t, slot, amount, words).unwrap_or(1)
        }
    };
    // What the replacements make of an ability's mana, and whether it can keep its own types.
    let replaced = |i: usize, ability, a: &crate::card::Ability| {
        if !a.cost().does(CostAction::Tap) {
            return (0, true, 0);
        }
        let amounts = a
            .product()
            .iter()
            .map(|term| count(battlefield[i], ability, a, term.amount));
        replaced_kinds(&live[i], amounts.map(usize::from).sum())
    };
    for (i, &slot) in battlefield.iter().enumerate() {
        let mut mask = 0;
        let intrinsic = s.intrinsic_mana(t, slot);
        if intrinsic != 0 {
            let (made, own, recolored) = replaced_kinds(&live[i], 1);
            mask |= made | own_after(own, recolored, intrinsic);
        }
        for (ability, a) in s.abilities(t, slot) {
            if a.kind() != AbilityKind::Mana {
                continue;
            }
            let (made, own, recolored) = replaced(i, ability, a);
            mask |= made;
            if !own && recolored == 0 {
                continue;
            }
            let mut kept = 0;
            for term in a.product() {
                if count(slot, ability, a, term.amount) == 0 {
                    continue;
                }
                kept |= match term.kinds {
                    Kinds::Fixed(bits) => bits,
                    Kinds::ColorsOfExiledWithThis => reference_exiled_colors(s, t, slot),
                    Kinds::ColorsOfThis => s.colors(t, slot).0,
                    Kinds::DeckColors => s.deck_colors(t, slot).0,
                    Kinds::IfControlsColor(color) => {
                        let words = s.ability_words(t, slot, ability);
                        let yours = vellum_card::effect::build::yours();
                        reference_colors_among(s, t, s.controller(slot), &yours, &words)
                            & (1 << color.index())
                    }
                    Kinds::IfExiledWithThis(color) => {
                        reference_exiled_colors(s, t, slot) & (1 << color.index())
                    }
                    Kinds::CommanderIdentity => s.commander_identity(t, s.controller(slot)),
                    Kinds::ColorsNotedInDraft(card) => {
                        t.draft_notes(s.controller(slot), card).colors.0
                    }
                    Kinds::ColorsOfMatchingInGraveyard(filter) => {
                        let words = s.ability_words(t, slot, ability);
                        s.graveyard_colors(t, s.controller(slot), *filter, &words)
                    }
                    Kinds::ColorsAmong(filter) => {
                        let words = s.ability_words(t, slot, ability);
                        reference_colors_among(s, t, s.controller(slot), filter, &words)
                    }
                    Kinds::Chosen => {
                        crate::mana::chosen_color(s, slot).map_or(0, |c| 1 << c.index())
                    }
                    Kinds::LastNoted => s.noted_mana(slot),
                    Kinds::LastNotedOf(color) => {
                        u8::from(s.noted_mana_of(slot, color) > 0) << color.index()
                    }
                    Kinds::Optional(color) => 1 << color.index(),
                    Kinds::CouldProduce(_)
                    | Kinds::ColorsCouldProduce(_)
                    | Kinds::PaidCouldProduce => 0,
                    // Any color: this bounds what the permanent could produce.
                    Kinds::DevotionColor | Kinds::DifferentColors => 0b1_1111,
                };
            }
            mask |= own_after(own, recolored, kept);
        }
        kinds[i] = mask;
    }
    for _ in 0..6 {
        let mut changed = false;
        for (i, &slot) in battlefield.iter().enumerate() {
            let mut extra = 0u8;
            let c = s.controller(slot);
            for (ability, a) in s.abilities(t, slot) {
                let (_, own, recolored) = replaced(i, ability, a);
                if a.kind() != AbilityKind::Mana || (!own && recolored == 0) {
                    continue;
                }
                let mut kept = 0;
                for term in a.product() {
                    // A term that asks for colors drops {C}, the sixth bit (see CR 105.1).
                    let (sub, colors_only) = if let Kinds::CouldProduce(sub) = term.kinds {
                        (sub, false)
                    } else if let Kinds::ColorsCouldProduce(sub) = term.kinds {
                        (sub, true)
                    } else {
                        continue;
                    };
                    let w = s.ability_words(t, slot, ability);
                    let n = count(slot, ability, a, term.amount);
                    if n == 0 {
                        continue;
                    }
                    for (j, &other) in battlefield.iter().enumerate() {
                        if sub.matches(s, t, other, c, &w) {
                            kept |= if colors_only {
                                kinds[j] & 0b1_1111
                            } else {
                                kinds[j]
                            };
                        }
                    }
                }
                extra |= own_after(own, recolored, kept);
            }
            if kinds[i] | extra != kinds[i] {
                kinds[i] |= extra;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let could = (battlefield.iter().enumerate())
        .filter(|(_, slot)| filter.matches(s, t, **slot, controller, words))
        .fold(0u8, |acc, (i, _)| acc | kinds[i]);
    Some(could)
}
