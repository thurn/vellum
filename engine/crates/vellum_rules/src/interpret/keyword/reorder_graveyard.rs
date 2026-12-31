//! "Reorder your graveyard as you choose" ([`vellum_card::PlayersEffect::ReorderGraveyard`]) and
//! "at random" ([`vellum_card::PlayersEffect::ReorderGraveyardAtRandom`]).
//!
//! Implements: none. An effect that lifts the rule on the order of a graveyard (see CR 404.2).

use vellum_card::{Players, Prompt, Purpose};

use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// Each of `players` puts their graveyard in any order. They pick one card at a time, the lowest
/// first, of those not placed yet. Picking none leaves the rest above in the order they had, so a
/// player who wants no change answers one question. No card changes zones, so each stays the
/// object it was. The outcome of the instruction before is kept.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    for player in run.in_turn_order(players) {
        let mut left = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        while run.state().each_token(left).several() {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::PileOrder).most(1);
            let Some(card) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
                break;
            };
            let lowest = game.state.arrange_lowest(card, left, player)?;
            left.remove(lowest);
        }
    }
    Ok(run.outcome())
}

/// Each of `players` has their graveyard put in a random order, drawn from the game's own
/// generator one card at a time, the lowest first. No card changes zones, and the outcome of the
/// instruction before is kept.
///
/// The draws are not recorded for a body that pauses: a graveyard holds more cards than a record
/// holds outcomes, and a body run again draws from the generator as it stood.
#[cold]
#[inline(never)]
pub(super) fn at_random<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    for player in run.in_turn_order(players) {
        let mut left = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        while run.state().each_token(left).several() {
            let game = run.game();
            let card = crate::chance::draw_in_game_order(game.state, game.table, left)?;
            let lowest = game.state.arrange_lowest(card, left, player)?;
            left.remove(lowest);
        }
    }
    Ok(run.outcome())
}
