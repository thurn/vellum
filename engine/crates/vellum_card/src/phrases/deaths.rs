//! Phrases for "whenever [a creature] dies" triggers.

use crate::{Filter, Players, Subject, Trigger, TriggerEvent, Types};

/// "Whenever another creature you own dies": a creature that this source's controller owns, other
/// than the source, went from the battlefield to a graveyard, whoever controlled it
/// ([CR 108.3]): "The owner of a card in the game is the player who started the game with it in
/// their deck." It triggers once for each such creature, a token among them.
///
/// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
pub const fn another_owned_creature_dies() -> Trigger {
    Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Owned(&Players::You),
        ])),
    )
}
