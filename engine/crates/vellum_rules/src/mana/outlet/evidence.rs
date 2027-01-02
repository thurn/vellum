//! The cards an outlet mana ability exiles to collect evidence, as "{T}, Collect evidence 3: Add
//! one mana of any color." does. They are chosen as for any other cost that collects evidence:
//! from the bottom of the graveyard up, until their mana values reach the number, and then as many
//! more as the player likes until they end the choice, up to
//! [`MOST_OUTLET_CARDS`].
//!
//! Implements: none. Chooses the cards that see CR 701.59a has exiled.

use crate::bitboard::Bitboard;
use crate::card::{Chosen, Prompt, Purpose};
use crate::casting::parts::{Offers, Total, total_options, total_payable};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{MOST_OUTLET_CARDS, State};
use crate::table::{GameTable, evidence_taken, outlet_takes};

/// Whether `able` holds enough objects for the way `chosen` of paying an outlet's cost: as many
/// as it takes, or cards with the total mana value of its evidence. When `without` is `Some`,
/// one token of that slot is reserved for the outlet's own cost (its twins may still pay).
pub(in crate::mana) fn enough<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: &Chosen,
    able: Bitboard<L::Slot>,
    without: Option<L::Slot>,
) -> bool {
    match evidence_taken(chosen) {
        Some(n) => total_payable(s, t, able, Total::ManaValue(n)),
        None => {
            let count = match without {
                Some(slot) => s.each_other_token(able, slot).count(),
                None => s.each_token(able).count(),
            };
            count >= outlet_takes(chosen).into()
        }
    }
}

/// The answers of the next pick toward evidence `n` from `able`, with the cards of `paid` picked:
/// [`Opt::Done`] first, once they reach it.
pub(crate) fn evidence_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    n: u8,
    able: Bitboard<L::Slot>,
    paid: Bitboard<L::Slot>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let graveyard = s.graveyard(player);
    let above = above(graveyard, paid);
    let total = Total::ManaValue(n);
    let mut options = total_options(s, t, total, above, able & !paid, paid, Offers::default())?;
    if s.unstacked(paid).count() == u32::from(MOST_OUTLET_CARDS) {
        options.retain(|&option| option == Opt::Done);
    }
    Ok(options)
}

/// The cards of `graveyard` above the last one of `paid`.
fn above<S: crate::ids::SlotId>(graveyard: &[S], paid: Bitboard<S>) -> &[S] {
    let from = (graveyard.iter())
        .rposition(|&slot| paid.contains(slot))
        .map_or(0, |last| last + 1);
    &graveyard[from..]
}

/// The question of that pick.
pub(crate) fn evidence_question<L: Layout>(
    player: Seat,
    n: u8,
    options: L::Queue<Opt<L>, OPTIONS>,
) -> Decision<L> {
    Decision {
        player,
        decider: player,
        kind: DecisionKind::ChooseUpTo,
        candidates: Candidates::Options(options),
        prompt: Prompt::new(Purpose::ExileCost).count(u16::from(n)),
        about: Bitboard::EMPTY,
        filter: None,
    }
}

/// The sets of cards that reach evidence `n` from which no card can be left out, the ones that
/// give up least mana value first: each holds `paid`, and else cards of `able` above them in
/// `player`'s graveyard, one set for each combination of mana values and card types. Which of two
/// cards that share both goes is the same for a cost that counts cards, their mana value or the
/// cards of a type.
pub(crate) fn evidence_sets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    n: u8,
    able: Bitboard<L::Slot>,
    paid: Bitboard<L::Slot>,
) -> Vec<Bitboard<L::Slot>> {
    let have = s.unstacked(paid).fold(0u64, |total, slot| {
        total.saturating_add(s.mana_value(t, slot))
    });
    let mut cards: Vec<(u64, u16, L::Slot)> = (above(s.graveyard(player), paid).iter())
        .filter(|&&slot| able.contains(slot))
        .map(|&slot| (s.mana_value(t, slot), s.types(t, slot).0, slot))
        .filter(|&(value, ..)| value > 0)
        .collect();
    // From the greatest value down, so that the last card of a set is its least: without it the
    // set falls short.
    cards.sort_by_key(|&(value, types, _)| std::cmp::Reverse((value, types)));
    let mut found = Vec::new();
    add_sets(
        &cards,
        u64::from(n).saturating_sub(have),
        paid,
        have,
        &mut found,
    );
    found.sort_by_key(|&(total, set): &(u64, Bitboard<L::Slot>)| (total, s.unstacked(set).count()));
    found.into_iter().map(|(_, set)| set).collect()
}

fn add_sets<S: crate::ids::SlotId>(
    cards: &[(u64, u16, S)],
    needs: u64,
    set: Bitboard<S>,
    total: u64,
    found: &mut Vec<(u64, Bitboard<S>)>,
) {
    if needs == 0 {
        found.push((total, set));
        return;
    }
    let mut tried = None;
    for (i, &(value, types, slot)) in cards.iter().enumerate() {
        if tried == Some((value, types)) {
            continue;
        }
        tried = Some((value, types));
        let mut with = set;
        with.insert(slot);
        let left = needs.saturating_sub(value);
        add_sets(
            &cards[i + 1..],
            left,
            with,
            total.saturating_add(value),
            found,
        );
    }
}
