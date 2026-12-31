//! Neighbours of the instructions each of some players carries out ([`PlayersEffect`]).

use vellum_card::{Effect, KeywordEffect, Players, PlayersEffect};

use super::super::super::super::operands::players;
use super::super::super::super::{Kind, leak};

/// The instruction for other players and nothing at all, and of the cards kept in hand one more
/// and one fewer.
pub(super) fn neighbours(effect: PlayersEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    let changed = |effect| Effect::Keyword(leak(KeywordEffect::Players(effect)));
    let of = |players: Players| match effect {
        PlayersEffect::ReorderGraveyard(_) => PlayersEffect::ReorderGraveyard(players),
        PlayersEffect::ReorderGraveyardAtRandom(_) => {
            PlayersEffect::ReorderGraveyardAtRandom(players)
        }
        PlayersEffect::PayLifeInTurns(_) => PlayersEffect::PayLifeInTurns(players),
        PlayersEffect::PayManaInTurns(_) => PlayersEffect::PayManaInTurns(players),
        PlayersEffect::KeepInHandShuffleRest { most, .. } => {
            PlayersEffect::KeepInHandShuffleRest { players, most }
        }
        PlayersEffect::LoseUnspentMana(_) => PlayersEffect::LoseUnspentMana(players),
        PlayersEffect::ExileOpponentTopFaceDown(_) => {
            PlayersEffect::ExileOpponentTopFaceDown(players)
        }
        PlayersEffect::ActivateManaAbilityOfEach { among, .. } => {
            PlayersEffect::ActivateManaAbilityOfEach { players, among }
        }
        PlayersEffect::TakeUnspentMana(_) => PlayersEffect::TakeUnspentMana(players),
    };
    for (name, players) in players(*effect.players()) {
        add(Kind::EffectPlayers, name, changed(of(players)));
    }
    if let PlayersEffect::KeepInHandShuffleRest { players, most } = effect {
        for most in [most.saturating_sub(1), most.saturating_add(1)] {
            let kept = PlayersEffect::KeepInHandShuffleRest { players, most };
            add(Kind::Keyword, format!("keep up to {most}"), changed(kept));
        }
    }
    if let PlayersEffect::TakeUnspentMana(players) = effect {
        let lost = changed(PlayersEffect::LoseUnspentMana(players));
        add(Kind::Keyword, "the mana is lost".to_owned(), lost);
    }
    add(Kind::Keyword, "no instruction".to_owned(), Effect::NOTHING);
}
