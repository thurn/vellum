//! [`PlayersEffect`]: instructions that each of some players carries out on their own hand,
//! graveyard, life total or mana pool.

use crate::effect::{Operands, Players};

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
    /// "Starting with you, each player may pay any amount of life. Repeat this process until no
    /// one pays life." What each player paid in all is [`crate::Amount::LifePaidThisWayBy`].
    /// Plague of Vermin.
    PayLifeInTurns(Players),
    /// "Each player chooses up to [most] cards in their hand, then shuffles the rest into their
    /// library." Every player chooses before anyone shuffles, and nobody sees what another keeps
    /// (see [CR 101.4]). Worldpurge.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    KeepInHandShuffleRest { players: Players, most: u8 },
    /// "Each player loses all unspent mana." It isn't the end of a step or phase, so an effect
    /// that keeps mana as those end doesn't stop it. Worldpurge.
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
}

impl PlayersEffect {
    /// The players who carry it out.
    pub const fn players(&self) -> &Players {
        match self {
            PlayersEffect::ReorderGraveyard(players)
            | PlayersEffect::PayLifeInTurns(players)
            | PlayersEffect::KeepInHandShuffleRest { players, .. }
            | PlayersEffect::LoseUnspentMana(players)
            | PlayersEffect::ExileOpponentTopFaceDown(players) => players,
        }
    }

    /// Whether carrying it out may ask a player to choose ([`crate::Effect::asks`]).
    pub(crate) const fn asks(&self) -> bool {
        match self {
            PlayersEffect::ReorderGraveyard(_)
            | PlayersEffect::PayLifeInTurns(_)
            | PlayersEffect::KeepInHandShuffleRest { .. }
            | PlayersEffect::ExileOpponentTopFaceDown(_) => true,
            PlayersEffect::LoseUnspentMana(_) => false,
        }
    }

    /// The expressions it holds ([`crate::Effect::operands`]).
    pub(crate) const fn operands(&self) -> Operands<'_> {
        Operands {
            players: Some(self.players()),
            ..Operands::NONE
        }
    }
}
