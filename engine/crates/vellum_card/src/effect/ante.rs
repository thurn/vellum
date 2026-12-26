//! [`AnteEffect`]: the instructions of a game played for ante.

use super::{Objects, Operands};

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
}

impl AnteEffect {
    /// The expressions it holds ([`crate::Effect::operands`]).
    pub(crate) const fn operands(&self) -> Operands<'_> {
        match self {
            AnteEffect::Ante(objects) | AnteEffect::ReturnFromAnte { except: objects } => {
                Operands {
                    objects: Some(objects),
                    ..Operands::NONE
                }
            }
        }
    }
}
