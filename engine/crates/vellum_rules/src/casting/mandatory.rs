//! A cast that a resolving effect instructs a player to make if able ([`CastTerms::mandatory`]):
//! whether they may still decline it.
//!
//! Implements: none. The start module declares the rules of offers to cast (CR 608.2g).

use crate::bitboard::Bitboard;
use crate::card::CastTerms;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

use super::costs::From;
use super::legal::{Situation, cast_options};

/// Takes [`Opt::Pass`] from `options`, the ways `player` has to cast one of `cards` on `terms` that
/// make the cast mandatory, if they can cast in one of those ways and activate no mana ability
/// ([CR 118.3c]): "Activating mana abilities is not mandatory, even if paying a cost is." So a
/// tax, a choice of costs, the costs of modes and what targets add are read as they are for any
/// cast, with only unspent mana and objects to pay them. With no other way, passing stays: the
/// player does nothing.
///
/// A play whose mana comes from lands alone ([`CastTerms::mana_only_from_lands`]) counts what those
/// lands can make too, and a land that can be played. The player who controls the one playing makes
/// them activate the mana abilities, as a ruling on Word of Command says: "You must order your opponent
/// to play the chosen card if it is possible to do so."
///
/// [CR 118.3c]: https://yawgatog.com/resources/magic-rules/#R1183c
#[inline]
pub(super) fn withdraw_pass<L: Layout>(
    game: &Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    terms: CastTerms,
    options: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if terms.mandatory && options.len() > 1 {
        if crate::mana::plays_from_lands(game.state, game.table, player) {
            options.retain(|option| !matches!(option, Opt::Pass));
            return Ok(());
        }
        withdraw(game.state, game.table, player, cards, terms, options)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn withdraw<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: Bitboard<L::Slot>,
    terms: CastTerms,
    options: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let now = Situation::offered_unspent(s, player, terms);
    let from = From::resolution(terms, None);
    let mut must: L::Queue<Opt<L>, OPTIONS> = Default::default();
    cast_options::<L, true, false>(s, t, &now, cards, from, &mut must)?;
    now.complete()?;
    if must
        .iter()
        .any(|way| options.iter().any(|option| option == way))
    {
        options.retain(|option| !matches!(option, Opt::Pass));
    }
    Ok(())
}
