//! The replacement of a player searching a library by a search of its top cards alone.
//!
//! Implements: none. Finds the cards that a search may look at (see CR 701.23f).

use vellum_card::{Ability, Replaced, Replacement, Rewrite};

use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;

/// The cards of `owner`'s library that `searcher` searches, where an effect has them search only
/// its top cards ([`Replacement::searches_top`]), and `None` where they search all of it. One AND
/// in a game with no such card.
///
/// The caller asks once for each search, before any card is found, and keeps the answer until the
/// search ends: a card that is found or cast does not bring the next one within the search. Aven
/// Mindcensor's ruling: "the top four cards remain the same throughout the entire search."
#[inline]
pub(crate) fn library_searched<L: Layout>(
    game: &mut Game<'_, L>,
    searcher: Seat,
    owner: Seat,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::SearchLibrary) {
        return Ok(None);
    }
    top_searched(game, searcher, owner)
}

/// [`library_searched`] in a game with a card that says so. The top cards of the top cards are
/// those of the effect that names the fewest, in any order of the effects, so nobody is asked for
/// one (see CR 616.1).
#[cold]
#[inline(never)]
fn top_searched<L: Layout>(
    game: &mut Game<'_, L>,
    searcher: Seat,
    owner: Seat,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::SearchLibrary(players),
            rewrite: Rewrite::SearchTop(n),
        } => s
            .is_for(&players, searcher, s.controller(slot))
            .then_some(n),
        _ => None,
    };
    let mut fewest = None;
    for (_, _, ability, n) in
        super::replacements(s, game.table, ReplacementKind::SearchLibrary, pick)
    {
        crate::coverage::hit(ability);
        fewest = Some(fewest.map_or(n, |least: u8| least.min(n)));
    }
    Ok(fewest.map(|n| crate::zones::library::top(s, owner, n.into())))
}
