//! [`Departure`]: which move a replacement by exile applies to.

/// Which move off the battlefield [`crate::Effect::ExiledInstead`] replaces with exile: a
/// replacement effect ([CR 614.1a]: "Effects that use the word 'instead' are replacement
/// effects.") that the instruction starts as it resolves, on each permanent it names then
/// ([CR 611.2c]). Each later move of that permanent applies it ([CR 614.6]), whatever causes
/// the move, even when the instruction before it dealt no damage. A permanent that changes
/// zones becomes a new object without it. Lava Coil and Elspeth's Smite use [`Departure::Dying`].
/// Unearth and Whip of Erebos use [`Departure::Leaving`].
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Departure {
    /// "If [it] would die this turn": a move from the battlefield to a graveyard, until end of
    /// turn ([CR 700.4]: "The term dies means 'is put into a graveyard from the battlefield.'").
    ///
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    Dying,
    /// "If it would die", for as long as this permanent stays on the battlefield.
    DyingIndefinitely,
    /// "If [it] would leave the battlefield": every move from the battlefield, for as long as
    /// the permanent stays there.
    Leaving,
}
