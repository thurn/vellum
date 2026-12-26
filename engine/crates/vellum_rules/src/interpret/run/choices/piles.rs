//! Cards every player sees, separated into two piles, one of which another player chooses
//! ([`vellum_card::ChoiceEffect::SeparateObjects`]).
//!
//! Implements: none. The rules on piles belong to the module that separates a library's cards.

use vellum_card::{Objects, Part, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

/// "Exile up to five target creature cards from graveyards. An opponent separates those cards
/// into two piles. Put all cards from the pile of your choice onto the battlefield under your
/// control and the rest into their owners' graveyards."
///
/// The separator picks the cards of the first pile, and the rest are the second (see CR 700.3a).
/// Either pile may be empty (see CR 700.3d), and the pile is asked for even then. With no card
/// nothing is asked. Which opponent separates is chosen as the instruction is reached (see CR
/// 608.2d). The outcome is the cards of the pile chosen.
#[cold]
#[inline(never)]
pub(super) fn separate_objects<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    (separator, chooser): (Players, Players),
    (chosen_zone, under_chooser, other_zone): (Zone, bool, Zone),
) -> Result<Outcome<L>, Stop> {
    let cards = run.scene().objects(objects);
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let Some(separator) = choices::choose_a_player(run, you, separator)? else {
        return Ok(Outcome::NOTHING);
    };
    let count = |cards: Bitboard<L::Slot>| u16::try_from(cards.count()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::SeparateRevealed)
        .part(Part::First)
        .count(count(cards));
    let mut first = Bitboard::EMPTY;
    while !(cards & !first).is_empty() {
        let left = cards & !first;
        let (game, resolution) = run.resolving();
        let prompt = prompt.most(count(left));
        let Some(slot) = choices::pick_or_end(game, resolution, separator, left, prompt)? else {
            break;
        };
        first.insert(slot);
    }
    let second = cards & !first;
    let Some(chooser) = choices::choose_a_player(run, you, chooser)? else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChooseRevealedPile).count(count(cards));
    let (chosen, other) = if choices::choose_pile(game, resolution, chooser, first, prompt)? {
        (first, second)
    } else {
        (second, first)
    };
    if under_chooser && chosen_zone == Zone::Battlefield {
        zones::put_onto_battlefield_under(game, chooser, chosen, false)?;
    } else {
        zones::move_all_by(game, you, chosen, chosen_zone, Reason::Effect)?;
    }
    // The chosen pile moves first, so that nothing entering finds the other pile there already:
    // the two move at one time.
    zones::move_all_by(game, you, other, other_zone, Reason::Effect)?;
    Ok(Outcome::acted_on(run.state(), chosen))
}
