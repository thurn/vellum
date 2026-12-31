//! Two players taking turns to exile the cards of a hand
//! ([`vellum_card::ChoiceEffect::AlternateExileFromHand`]).
//!
//! Implements: none. The rules on revealing, exiling and zones belong to other modules.

use vellum_card::{Players, Prompt, Purpose, Zone};

use crate::actions::exile::exile;
use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::ZoneKey;
use crate::zones;

/// `player` reveals their hand, and then they and the controller take turns, `player` first, to
/// exile one card of it, until none is left (see CR 608.2d). The cards `player` exiled then
/// return to their hand and the others go to the graveyard, all at once.
#[cold]
#[inline(never)]
pub(super) fn exile_from_hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(owner) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let you = run.you();
    let mut left = run
        .state()
        .only_cards(run.state().zone(ZoneKey::Of(owner, Zone::Hand)));
    for slot in run.state().unstacked(left).sorted(|slot| slot) {
        reveal(run.game(), owner, slot);
    }
    let (mut theirs, mut yours) = (Bitboard::EMPTY, Bitboard::EMPTY);
    let mut their_turn = true;
    while !left.is_empty() {
        let chooser = if their_turn { owner } else { you };
        let (game, resolution) = run.resolving();
        let card = choices::pick(
            game,
            resolution,
            chooser,
            left,
            Prompt::new(Purpose::ExileCost),
        )?;
        left.remove(card);
        exile(game, chooser, Bitboard::single(card))?;
        if their_turn {
            theirs.insert(card);
        } else {
            yours.insert(card);
        }
        their_turn = !their_turn;
    }
    let exiled = run.state().in_zone(Zone::Exile);
    let game = run.game();
    game.sink.together();
    let moved = zones::move_all_by(game, owner, theirs & exiled, Zone::Hand, Reason::Effect)
        .and_then(|()| {
            zones::move_all_by(game, owner, yours & exiled, Zone::Graveyard, Reason::Effect)
        });
    game.sink.apart();
    moved?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}
