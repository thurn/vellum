//! Where the cards an instruction leaves in a library go, and in what order.

#[cfg(doc)]
use crate::effect::{Effect, Taken};

/// The order cards put on the bottom of a library at the same time go there in
/// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two or
/// more cards in a specific position in a library at the same time, the owner of those cards
/// may arrange them in any order. That library's owner doesn't reveal the order in which the
/// cards go into the library."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LibraryOrder {
    /// "In any order": the player chooses.
    Any,
    /// "In a random order".
    Random,
}

/// Where the remaining cards of an [`Effect::Dig`] go and in what order (CR 401.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LibraryRest {
    /// "On the bottom of [their] library in [order]".
    Bottom(LibraryOrder),
    /// Back on top of their library in any order.
    Top,
    /// Into their graveyard.
    Graveyard,
    /// "Exile the rest": into exile, face up, together.
    Exile,
    /// "Into [their] hand", together. They are not revealed ([CR 402.3]): "A player may arrange
    /// their hand in any convenient fashion and look at it at any time."
    ///
    /// [CR 402.3]: https://yawgatog.com/resources/magic-rules/#R4023
    Hand,
    /// "Then shuffle": they stay in the library, which is shuffled once, also when nothing
    /// was taken ([CR 701.24a]): "To shuffle a library or a face-down pile of cards, randomize
    /// the cards within it". Only beside a [`Taken::Choose`].
    ///
    /// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
    Shuffled,
    /// "Put the other looked-at card on top of or on the bottom of that library": the player
    /// who looked chooses for each card left, a yes for the top. Only beside a
    /// [`Taken::Choose`], with nothing kept on top. Write into Being.
    TopOrBottom,
}
