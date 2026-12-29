//! "You may have [objects] become a copy of [matching] card from among those cards [duration]"
//! ([`vellum_card::ChoiceEffect::MayCopyCardThatLeft`]).
//!
//! Implements: none. Offers and applies a printed-card copy choice.

use vellum_card::{Duration, Filter, Objects, Prompt, Purpose};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::copy_values::apply_printed_copy;
use crate::decision::{DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::query::Copiable;

/// Offers the controller a choice of one of the printed cards carried by the resolving trigger
/// that `matching` accepts by its characteristics in a graveyard (its front face, or both halves
/// of a split card; see CR 709.4), or to decline (see CR 608.2d). Skips the choice when no
/// carried card matches or no permanent in `objects` is on the battlefield. If a card is chosen,
/// `objects` become a copy of its printed values (see CR 707.2) for `duration`.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    matching: Filter,
    duration: Duration,
) -> Result<Outcome<L>, Stop> {
    if run.permanents(objects).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let Some(&info) = run.resolution().entry.info() else {
        return Ok(Outcome::NOTHING);
    };
    let you = run.you();
    let words = run.state().entry_words(&run.resolution().entry);
    let table = run.game().table;
    let cards: Vec<L::Card> = run
        .state()
        .carried_printed_cards(info)
        .filter(|&card| {
            vellum_kernel::filter::matches_outside(&matching, table.def(card), you, &words, 0)
        })
        .collect();
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for place in 1..=cards.len() {
        let number = L::Count::try_from_usize(place).ok_or_else(Full::here)?;
        options.push(Opt::Number(number))?;
    }
    options.push(Opt::Done)?;
    let (game, resolution) = run.resolving();
    let chosen = choices::option(
        game,
        resolution,
        you,
        DecisionKind::ChooseUpTo,
        options.iter().copied(),
        Prompt::new(Purpose::Choose).most(1),
        Bitboard::EMPTY,
    )?;
    let Opt::Number(place) = chosen else {
        return Ok(Outcome::NOTHING);
    };
    let card = cards[place.to_usize() - 1];
    let values = Copiable::of_card(card).with_other_half();
    Ok(apply_printed_copy(run, objects, values, duration)?)
}
