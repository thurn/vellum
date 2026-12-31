//! [`PlayersEffect`]: instructions that each of some players carries out on their own hand,
//! graveyard, life total or mana pool.

use crate::effect::{Operands, Players};
use crate::filter::Filter;

/// Instructions that players carry out on their own zones, life or mana, reached through
/// [`crate::KeywordEffect::Players`].
#[derive(Clone, Copy, Debug)]
pub enum PlayersEffect {
    /// "Reorder your graveyard as you choose." Without it (see [CR 404.2]) a player "can examine
    /// the cards in any graveyard at any time but normally can't change their order". No card
    /// changes zones, so none becomes a new object and nothing triggers. Fossil Find.
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    ReorderGraveyard(Players),
    /// "That player reorders their graveyard at random." The order is drawn from the game's own
    /// generator (see [CR 404.2]), so nobody is asked. No card changes zones. Search for
    /// Survivors.
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    ReorderGraveyardAtRandom(Players),
    /// "Starting with you, each player may pay any amount of life. Repeat this process until no
    /// one pays life." What each player paid in all is [`crate::Amount::LifePaidThisWayBy`].
    /// Plague of Vermin.
    PayLifeInTurns(Players),
    /// "Each player may pay any amount of mana", once round, in turn order from the active player
    /// (see [CR 101.4]). Each pays before the next is asked. What each paid is
    /// [`crate::Amount::ManaPaidThisWayBy`]. Liege of the Hollows.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    PayManaInTurns(Players),
    /// "Each player chooses up to [most] cards in their hand, then shuffles the rest into their
    /// library." Every player chooses before anyone shuffles, and nobody sees what another keeps
    /// (see [CR 101.4]). Worldpurge.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    KeepInHandShuffleRest { players: Players, most: u8 },
    /// "Each player loses all unspent mana." It isn't the end of a step or phase, so an effect
    /// that keeps mana as those end doesn't stop it. [`crate::Amount::ThatMany`] after it is how much
    /// mana they lost. Worldpurge.
    LoseUnspentMana(Players),
    /// "That player exiles the top card of one of their opponents' libraries face down." Each player
    /// chooses the opponent, who is not targeted, and alone may look at the card for as long as it
    /// stays exiled ([CR 406.3]). The card is linked to the object whose ability it is
    /// ([CR 607.2a]), and the look tells which player exiled it
    /// ([`crate::Governed::PlayOwnExiledWithThis`]). Shared Fate.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExileOpponentTopFaceDown(Players),
    /// "Target player activates a mana ability of each land they control." `among` says which of the
    /// permanents that the player controls. The player chooses the order and which ability of each,
    /// and passes over a permanent none of whose mana abilities can be activated then. Each is
    /// activated as at any other time, so its costs are paid and what triggers on a permanent tapped
    /// for mana does. Drain Power.
    ActivateManaAbilityOfEach { players: Players, among: Filter },
    /// "That player loses all unspent mana and you add the mana lost this way." The mana keeps its
    /// type, and "which permanents, spells, and/or abilities produced that mana are unchanged, as are
    /// any restrictions or additional effects associated with any of that mana" (see [CR 106.13]).
    /// Drain Power.
    ///
    /// [CR 106.13]: https://yawgatog.com/resources/magic-rules/#R10613
    TakeUnspentMana(Players),
}

impl PlayersEffect {
    /// The players who carry it out.
    pub const fn players(&self) -> &Players {
        match self {
            PlayersEffect::ReorderGraveyard(players)
            | PlayersEffect::ReorderGraveyardAtRandom(players)
            | PlayersEffect::PayLifeInTurns(players)
            | PlayersEffect::PayManaInTurns(players)
            | PlayersEffect::KeepInHandShuffleRest { players, .. }
            | PlayersEffect::LoseUnspentMana(players)
            | PlayersEffect::ExileOpponentTopFaceDown(players)
            | PlayersEffect::ActivateManaAbilityOfEach { players, .. }
            | PlayersEffect::TakeUnspentMana(players) => players,
        }
    }

    /// Whether carrying it out may ask a player to choose ([`crate::Effect::asks`]).
    pub(crate) const fn asks(&self) -> bool {
        match self {
            PlayersEffect::ReorderGraveyard(_)
            | PlayersEffect::PayLifeInTurns(_)
            | PlayersEffect::PayManaInTurns(_)
            | PlayersEffect::KeepInHandShuffleRest { .. }
            | PlayersEffect::ExileOpponentTopFaceDown(_)
            | PlayersEffect::ActivateManaAbilityOfEach { .. } => true,
            PlayersEffect::ReorderGraveyardAtRandom(_)
            | PlayersEffect::LoseUnspentMana(_)
            | PlayersEffect::TakeUnspentMana(_) => false,
        }
    }

    /// The expressions it holds ([`crate::Effect::operands`]).
    pub(crate) const fn operands(&self) -> Operands<'_> {
        let filter = if let PlayersEffect::ActivateManaAbilityOfEach { among, .. } = self {
            Some(among)
        } else {
            None
        };
        Operands {
            players: Some(self.players()),
            filter,
            ..Operands::NONE
        }
    }
}
