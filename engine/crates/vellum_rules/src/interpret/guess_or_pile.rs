//! Counting the spells and abilities that cause a player to guess or to group cards or permanents
//! into a pile ([`vellum_card::Tally::GuessesAndPiles`]).
//!
//! Implements: none. The rules on piles belong to the module that separates a library's cards.

use vellum_card::Span;

use super::Run;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::Count;

/// Counts the resolving spell or ability for its controller as one that caused a player to guess or
/// to group cards or permanents into a pile ([`vellum_card::Tally::GuessesAndPiles`]): once, however
/// many such instructions it has and however many players each asks. An instruction calls this once
/// it is sure to ask somebody. One load of the table in a game with no card that reads the count.
pub(crate) fn note_guess_or_pile<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<(), Full> {
    let you = run.you();
    let (game, resolution) = run.resolving();
    let count = Count::GuessesAndPiles;
    if (game.table).tally_place(count, Span::ThisTurn).is_none()
        || std::mem::replace(&mut resolution.guessed_or_piled, true)
    {
        return Ok(());
    }
    game.state.count(game.table, count, you)?;
    // A static ability may read a count of the turn.
    crate::continuous::layers::rederive(game.state, game.table)
}
