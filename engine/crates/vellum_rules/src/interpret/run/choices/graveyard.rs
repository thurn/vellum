//! "Each opponent chooses two cards in their graveyard and exiles the rest"
//! ([`vellum_card::ChoiceEffect::KeepInGraveyardExileRest`]).
//!
//! Implements: none. The rules on choices made on resolution and on exile belong to other
//! modules.

use vellum_card::{Players, Prompt, Purpose};

use crate::actions::exile::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// Each of `players` in turn order chooses `keep` cards of their own graveyard (see CR 101.4),
/// and then all the other cards of those graveyards are exiled at once. A player with no more
/// than `keep` cards is asked nothing. The outcome is the cards exiled.
pub(super) fn keep_and_exile_rest<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    keep: u8,
) -> Result<Outcome<L>, Stop> {
    let mut rest = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        let mut left = run.state().only_cards(graveyard);
        if left.count() <= u32::from(keep) {
            continue;
        }
        for _ in 0..keep {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose);
            let kept = choices::pick(game, resolution, player, left, prompt)?;
            left.remove(kept);
        }
        rest |= left;
    }
    if rest.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(rest)?;
    let taker = run.taker();
    exile(run.game(), taker, rest)?;
    Ok(run.now_exiled(rest)?)
}
