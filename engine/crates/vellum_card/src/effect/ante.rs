//! [`AnteEffect`]: the instructions of a game played for ante.

use super::{Objects, Operands, Players};
use crate::ids::Zone;

/// An instruction about the ante zone ([CR 407.4]), reached through
/// [`crate::KeywordEffect::Ante`]. Every card that says one also says
/// [`crate::Ability::ONLY_FOR_ANTE`].
///
/// [CR 407.4]: https://yawgatog.com/resources/magic-rules/#R4074
#[derive(Clone, Copy, Debug)]
pub enum AnteEffect {
    /// "Ante [objects]" ([CR 407.4]): "To ante an object is to put that object into the ante zone
    /// from whichever zone it’s currently in. The owner of an object is the only player who can
    /// ante that object." The player who carries out the instruction is its controller, or for a
    /// card in a library the player whose library it is, so an object elsewhere that the
    /// controller doesn't own stays where it is. "Each player antes the top card of their
    /// library" is one instruction about every player's top card, and a player whose library is
    /// empty antes nothing. [`crate::Condition::Did`] after it asks whether anything moved, and
    /// [`Objects::Those`] is what did. Demonic Attorney.
    ///
    /// [CR 407.4]: https://yawgatog.com/resources/magic-rules/#R4074
    Ante(Objects),
    /// "Put all other cards you own from the ante into your graveyard": every card in the ante
    /// zone that the controller owns moves but `except`, the card just anted
    /// ([`Objects::Those`]). Cards that say so are "the only cards that can add or remove cards
    /// from the ante zone" ([CR 407.3]). Jeweled Bird.
    ///
    /// [CR 407.3]: https://yawgatog.com/resources/magic-rules/#R4073
    ReturnFromAnte { except: Objects },
    /// "[Player] owns [cards]" ([CR 407.3]): "These are the only cards that can add or remove
    /// cards from the ante zone or change a card’s owner." Each card stays where it is, and stays
    /// the same object, so a target is still that target. A permanent keeps its controller. A
    /// token is no card, so its owner doesn't change. [`Objects::Those`] after it is the cards the
    /// player owns now. Darkpact and Bronze Tablet.
    ///
    /// [CR 407.3]: https://yawgatog.com/resources/magic-rules/#R4073
    BecomeOwner { player: Players, cards: Objects },
    /// "Exchange [that card] with the top card of your library", of one card in the ante zone
    /// that the controller owns: it goes on top of their library as the card that was there goes
    /// to the ante zone. With an empty library neither moves ([CR 701.12a]): "if the entire
    /// exchange can’t be completed, no part of the exchange occurs." Darkpact.
    ///
    /// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
    ExchangeWithLibraryTop(Objects),
    /// "Exchange ownership of [card] and [this card]. Put [card] into your [`to`](Zone) and [this
    /// card] from anywhere into that player's graveyard. This change in ownership is permanent."
    /// (see [CR 407.3]): each card's owner becomes the other's, and then each goes to its new
    /// owner's zone. This card is the one that was the ability's source, in whatever zone it is by
    /// then, since its ability sacrificed it. Unless both are cards, with two different owners,
    /// nothing changes and nothing moves ([CR 701.12a]): "if the entire exchange can’t be
    /// completed, no part of the exchange occurs." [`Objects::Those`] after it is both cards.
    /// Tempest Efreet and Timmerian Fiends.
    ///
    /// [CR 407.3]: https://yawgatog.com/resources/magic-rules/#R4073
    /// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
    ExchangeOwnership { with: Objects, to: Zone },
}

impl AnteEffect {
    /// The expressions it holds ([`crate::Effect::operands`]).
    pub(crate) const fn operands(&self) -> Operands<'_> {
        match self {
            AnteEffect::Ante(objects)
            | AnteEffect::ReturnFromAnte { except: objects }
            | AnteEffect::ExchangeWithLibraryTop(objects)
            | AnteEffect::ExchangeOwnership { with: objects, .. } => Operands {
                objects: Some(objects),
                ..Operands::NONE
            },
            AnteEffect::BecomeOwner { player, cards } => Operands {
                players: Some(player),
                objects: Some(cards),
                ..Operands::NONE
            },
        }
    }

    /// The player the sentence is about, where it names one ([`crate::KeywordEffect::subject`]).
    pub(crate) const fn subject(&self) -> Option<Players> {
        match self {
            AnteEffect::BecomeOwner { player, .. } => Some(*player),
            AnteEffect::Ante(_)
            | AnteEffect::ReturnFromAnte { .. }
            | AnteEffect::ExchangeWithLibraryTop(_)
            | AnteEffect::ExchangeOwnership { .. } => None,
        }
    }
}
