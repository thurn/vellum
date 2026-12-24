//! What a player pays for a spell an effect lets them cast, rather than its mana cost.

/// An alternative cost an effect gives the spell it lets a player cast
/// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)): "An alternative cost is a
/// cost listed in a spell's text, or applied to it from another effect, that its controller
/// may pay rather than paying the spell's mana cost."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastSubstitute {
    /// "By discarding a card."
    DiscardACard,
}
