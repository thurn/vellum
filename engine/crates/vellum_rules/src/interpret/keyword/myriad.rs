//! Myriad ([CR 702.116]).
//!
//! [CR 702.116]: https://yawgatog.com/resources/magic-rules/#R702116

use vellum_card::{Place, Players, Prompt, Purpose};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::stack::delayed_triggers;
use crate::state::TriggeredAbility;
use crate::zones::tokens;

/// [`KeywordEffect::Myriad`](vellum_card::KeywordEffect::Myriad) ([CR 702.116a]): "for each
/// opponent other than defending player, you may create a token that’s a copy of this creature
/// that’s tapped and attacking that player or a planeswalker they control. If one or more tokens
/// are created this way, exile the tokens at end of combat."
///
/// The ability's controller is asked about each of those opponents in turn order, and the tokens
/// said yes to are then created together ([`tokens::create_copy_attacking_each`]). The defending
/// player is the one the creature attacks as the ability resolves: that player, or the controller
/// of the planeswalker or the protector of the battle it attacks (see CR 508.5). Once the creature
/// attacks nobody, it is the one recorded as the creature was declared an attacker. In a game of
/// two there is no other opponent, so nothing is asked.
///
/// The delayed ability ([`TriggeredAbility::myriad_exile`]) carries exactly those tokens, so each
/// resolution of myriad exiles its own, even one that another player controls by then. The outcome
/// is the tokens.
///
/// [CR 702.116a]: https://yawgatog.com/resources/magic-rules/#R702116a
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let defending = (run.resolution().entry.object())
        .filter(|&source| run.state().is_current(source))
        .and_then(|source| run.state().defending_player(source.slot))
        .map_or_else(
            || run.scene().players(Players::DefendingPlayer),
            PlayerSet::only,
        );
    let others: Vec<Seat> = run
        .in_turn_order(Players::EachOpponent)
        .filter(|&opponent| !defending.contains(opponent))
        .collect();
    let mut attacked = Vec::with_capacity(others.len());
    for opponent in others {
        // The question names the opponent by a count one more than their seat, since no object of
        // theirs is part of it.
        let seat = u16::try_from(opponent.index()).unwrap_or(u16::MAX - 1);
        let prompt = Prompt::new(Purpose::May)
            .places(Place::Battlefield, Place::None)
            .count(seat + 1);
        let (game, resolution) = run.resolving();
        if choices::yes_no(game, resolution, you, prompt, Bitboard::EMPTY)? {
            attacked.push(opponent);
        }
    }
    if attacked.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let tokens = tokens::create_copy_attacking_each(run, &attacked)?;
    if !tokens.is_empty() {
        let (game, resolution) = run.resolving();
        let of = delayed_triggers::source_of(resolution, TriggeredAbility::myriad_exile());
        game.state
            .delay_trigger(game.sink, of, L::Count::default(), tokens, None)?;
    }
    Ok(Outcome::acted_on(run.state(), tokens))
}
