//! Mill ([CR 701.17](https://yawgatog.com/resources/magic-rules/#R70117)).
//!
//! Implements: CR 701.17

use vellum_card::{Amount, Players};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;
use crate::{zones, zones::library};

/// `player` mills `n` cards ([`mill_each`]). Returns the cards that left the library.
pub fn mill<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: L::Count,
) -> Result<Bitboard<L::Slot>, Full> {
    mill_each(game, PlayerSet::only(player), n)
}

/// Each of `players` mills `n` cards in one instruction, in turn order
/// ([CR 701.17a](https://yawgatog.com/resources/magic-rules/#R70117a)): "For a player to
/// mill a number of cards, that player puts that many cards from the top of their library
/// into their graveyard." [CR 701.17b](https://yawgatog.com/resources/magic-rules/#R70117b):
/// "A player can't mill a number of cards greater than the number of cards in their
/// library." An effect may have a player mill more than that
/// ([`crate::replacement::cards_milled`]).
///
/// Abilities that trigger on milled cards see them once every player has milled. Returns the cards
/// that left the libraries.
pub fn mill_each<L: Layout>(
    game: &mut Game<'_, L>,
    players: PlayerSet,
    n: L::Count,
) -> Result<Bitboard<L::Slot>, Full> {
    use vellum_kernel::UnsignedNumber as _;
    let heard = (game.table.listens_anywhere()).hears(crate::replacement::event::EventKind::Acted);
    let mut all = Bitboard::EMPTY;
    let mut piles = Vec::new();
    for player in game.state.players_in_turn_order(players) {
        let n = crate::replacement::cards_milled(game, player, n)?;
        let limit = u32::try_from(game.state.library(player).len()).unwrap_or(u32::MAX);
        let clamped = u32::try_from(n.to_u64()).unwrap_or(u32::MAX).min(limit);
        let top = library::top(game.state, player, clamped);
        zones::move_all_by(game, player, top, Zone::Graveyard, Reason::Mill)?;
        if game.table.can(Capability::ReadsMilledGraveyard) {
            game.state.note_milled_this_turn(top)?;
        }
        let milled = top & !game.state.zone(ZoneKey::Of(player, Zone::Library));
        all |= milled;
        if heard && !milled.is_empty() {
            piles.push((player, milled));
        }
    }
    if !piles.is_empty() {
        crate::stack::trigger::milled(game.state, game.table, &piles)?;
    }
    Ok(all)
}

/// [`Effect::Mill`](vellum_card::Effect::Mill): "[Player] mills [count] cards" (CR 701.17a).
/// The outcome is the cards that left the library.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let count = run.scene().amount(count)?;
    let players = run.scene().players(players);
    let milled = mill_each(run.game(), players, count)?;
    if run.game().table.can(Capability::ReadsKeptObjects) {
        run.keep_milled(milled);
    }
    Ok(Outcome::acted_on(run.state(), milled))
}
