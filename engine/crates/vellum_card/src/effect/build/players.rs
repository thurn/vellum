//! Builders of the instructions that each of some players carries out on their own zones, life
//! or mana ([`PlayersEffect`]).
//!
//! Each gives a [`KeywordEffect`], which the card wraps itself, as
//! `Effect::Keyword(&reorder_graveyard(you()))`: a `const fn` can't make a `static` of its
//! argument, and [`crate::Effect::Keyword`] holds a reference to one.

use crate::effect::{Effect, KeywordEffect, Players, PlayersEffect};
use crate::filter::Filter;

/// [`PlayersEffect::ReorderGraveyard`]: "Reorder your graveyard as you choose."
pub const fn reorder_graveyard(player: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::ReorderGraveyard(player))
}

/// [`PlayersEffect::ReorderGraveyardAtRandom`]: "Reorder your graveyard at random."
pub const fn reorder_graveyard_at_random(player: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::ReorderGraveyardAtRandom(player))
}

/// [`PlayersEffect::PayLifeInTurns`]: "Starting with you, each player may pay any amount of life.
/// Repeat this process until no one pays life." A later instruction reads what a player paid as
/// [`crate::Amount::LifePaidThisWayBy`].
pub const fn pay_life_in_turns(players: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::PayLifeInTurns(players))
}

/// [`PlayersEffect::PayManaInTurns`]: "Each player may pay any amount of mana", in turn order
/// from the active player. A later instruction reads what a player paid as
/// [`crate::Amount::ManaPaidThisWayBy`].
pub const fn pay_mana_in_turns(players: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::PayManaInTurns(players))
}

/// [`ChoiceEffect::ChooseWithMostLife`](crate::ChoiceEffect::ChooseWithMostLife): "choose [one of
/// `among`] with the most life among [them]". The player chosen is [`Players::Chosen`].
pub const fn choose_player_with_most_life(among: Players) -> Effect {
    Effect::Choice(crate::ChoiceEffect::ChooseWithMostLife(among))
}

/// "Choose a player who cast one or more [spells] this turn. [This] deals damage to that player equal
/// to half the damage dealt by one of those spells this turn, rounded down"
/// ([`crate::ChoiceEffect::DealHalfOfSpellsDamage`]). Backdraft.
pub const fn deal_half_of_spells_damage(spells: &'static crate::Filter) -> Effect {
    Effect::Choice(crate::ChoiceEffect::DealHalfOfSpellsDamage { spells })
}

/// [`PlayersEffect::KeepInHandShuffleRest`]: "Each player chooses up to [most] cards in their
/// hand, then shuffles the rest into their library."
pub const fn keep_in_hand_shuffle_rest(players: Players, most: u8) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::KeepInHandShuffleRest { players, most })
}

/// [`PlayersEffect::LoseUnspentMana`]: "Each player loses all unspent mana."
pub const fn lose_unspent_mana(players: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::LoseUnspentMana(players))
}

/// [`PlayersEffect::ExileOpponentTopFaceDown`]: "That player exiles the top card of one of their
/// opponents' libraries face down."
pub const fn exile_opponent_top_face_down(players: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::ExileOpponentTopFaceDown(players))
}

/// [`PlayersEffect::ActivateManaAbilityOfEach`]: "Target player activates a mana ability of each land
/// they control."
pub const fn activate_mana_ability_of_each(players: Players, among: Filter) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::ActivateManaAbilityOfEach { players, among })
}

/// [`PlayersEffect::TakeUnspentMana`]: "that player loses all unspent mana and you add the mana lost
/// this way."
pub const fn take_unspent_mana(from: Players) -> KeywordEffect {
    KeywordEffect::Players(PlayersEffect::TakeUnspentMana(from))
}
