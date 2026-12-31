//! Neighbours of the choices several players make before anything is done ([`JointChoice`]).

use vellum_card::{ChoiceEffect, Effect, Filter, JointChoice, Players};

use super::super::super::super::targets::{Scope, filters_matching};
use super::super::super::accepted;
use super::Kind;

/// Neighbours of the instruction that makes `choice`.
pub(super) fn neighbours(choice: JointChoice, add: &mut impl FnMut(Kind, String, Effect)) {
    match choice {
        JointChoice::TapOneForEach {
            players,
            among,
            then,
        } => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::Joint(JointChoice::TapOneForEach {
                    players,
                    among,
                    then,
                }))
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, among));
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
        // "Each other player" and "each opponent" are the same players, so only the controller,
        // who has drawn already, may be added.
        JointChoice::DrawThenOffer { players, then } if players != Players::EachPlayer => {
            let players = Players::EachPlayer;
            let everyone = Effect::Choice(ChoiceEffect::Joint(JointChoice::DrawThenOffer {
                players,
                then,
            }));
            add(Kind::EffectPlayers, "each player".to_owned(), everyone);
        }
        JointChoice::OwnThenOwn { first, then, among } => {
            let build = |first, then, among| {
                Effect::Choice(ChoiceEffect::Joint(JointChoice::OwnThenOwn {
                    first,
                    then,
                    among,
                }))
            };
            add(
                Kind::EffectPlayers,
                "choose in the other order".to_owned(),
                build(then, first, among),
            );
            let valid = |filter: Filter| accepted(build(first, then, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(first, then, changed));
            }
        }
        // What it offers is mutated as the effects they are.
        JointChoice::OfferEach { .. }
        | JointChoice::CollectEach { .. }
        | JointChoice::ShuffleSearchers
        | JointChoice::KeepColorByController
        | JointChoice::DistinctPlayers(_)
        | JointChoice::NoStrongerThanYours(_)
        | JointChoice::BalanceDiscardingFirst
        | JointChoice::CountersOnChosen { .. }
        | JointChoice::DrawThenGain { .. }
        | JointChoice::DrawThenOffer { .. } => {}
    }
}
