//! Independent reference for the mana types a permanent could produce.
//!
//! Implements: none. Checks the mana rules against the engine.

use vellum_card::Kinds;

use crate::card::{AbilityKind, Amount, Words};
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

/// Independent least-fixed-point computation of the mana types permanents matching `filter`
/// could produce (see CR 106.7), sharing no code with `mana::changes::could_produce`.
#[allow(clippy::too_many_lines, reason = "one arm per kind of mana")]
pub(super) fn reference_could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &vellum_card::Filter,
    words: &Words,
) -> u8 {
    let battlefield = s.battlefield();
    let mut kinds = vec![0u8; battlefield.len()];
    for (i, &slot) in battlefield.iter().enumerate() {
        let mut mask = s.intrinsic_mana(t, slot);
        for (ability, a) in s.abilities(t, slot) {
            if a.kind() != AbilityKind::Mana {
                continue;
            }
            for term in a.product() {
                let n = if let Amount::Fixed(n) = term.amount {
                    n
                } else if crate::table::counted_removal(a).is_some() {
                    // How many counters its cost removes is no part of what it could make.
                    1
                } else {
                    crate::interpret::amount_through(
                        s,
                        t,
                        slot,
                        term.amount,
                        Some(s.ability_words(t, slot, ability)),
                    )
                    .unwrap_or(1)
                };
                if n == 0 {
                    continue;
                }
                mask |= match term.kinds {
                    Kinds::Fixed(bits) => bits,
                    Kinds::ColorsOfExiledWithThis => reference_exiled_colors(s, t, slot),
                    Kinds::ColorsOfThis => s.colors(t, slot).0,
                    Kinds::IfControlsColor(color) => {
                        let words = s.ability_words(t, slot, ability);
                        let yours = vellum_card::effect::build::yours();
                        reference_colors_among(s, t, s.controller(slot), &yours, &words)
                            & (1 << color.index())
                    }
                    Kinds::IfExiledWithThis(color) => {
                        reference_exiled_colors(s, t, slot) & (1 << color.index())
                    }
                    Kinds::CommanderIdentity => t.commander_identity(s.controller(slot)),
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
                    Kinds::CouldProduce(_) | Kinds::ColorsCouldProduce(_) => 0,
                    // Any color: this bounds what the permanent could produce.
                    Kinds::DevotionColor | Kinds::DifferentColors => 0b1_1111,
                };
            }
        }
        kinds[i] = mask;
    }
    for _ in 0..6 {
        let mut changed = false;
        for (i, &slot) in battlefield.iter().enumerate() {
            let mut extra = 0u8;
            let c = s.controller(slot);
            for (ability, a) in s.abilities(t, slot) {
                if a.kind() != AbilityKind::Mana {
                    continue;
                }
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
                    let n = if let Amount::Fixed(n) = term.amount {
                        n
                    } else {
                        crate::interpret::amount_through(s, t, slot, term.amount, Some(w))
                            .unwrap_or(1)
                    };
                    if n == 0 {
                        continue;
                    }
                    for (j, &other) in battlefield.iter().enumerate() {
                        if sub.matches(s, t, other, c, &w) {
                            extra |= if colors_only {
                                kinds[j] & 0b1_1111
                            } else {
                                kinds[j]
                            };
                        }
                    }
                }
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
    battlefield
        .iter()
        .enumerate()
        .filter(|(_, slot)| filter.matches(s, t, **slot, controller, words))
        .fold(0u8, |acc, (i, _)| acc | kinds[i])
}
