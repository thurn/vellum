//! What a zone-change replacement in the Effects store does ([`super::Payload::Move`]).
//!
//! Implements: none. Names the replacements, which the rules apply as an object moves.

/// A replacement of where an object goes
/// (see [CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
/// word 'instead' are replacement effects."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoveReplacement {
    /// "If it would be put into a graveyard, exile it instead."
    ExileInsteadOfGraveyard,
    /// What paying a flashback cost does to the spell
    /// (see [CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "If the flashback
    /// cost was paid, exile this card instead of putting it anywhere else any time it would
    /// leave the stack."
    Flashback,
    /// "If it would leave the battlefield, exile it instead of putting it anywhere else", as
    /// unearth (see [CR 702.84a](https://yawgatog.com/resources/magic-rules/#R70284a)) and Whip of
    /// Erebos say of the permanent they return: "If it would leave the battlefield, exile it
    /// instead of putting it anywhere else."
    ExileInsteadOfLeaving,
}
