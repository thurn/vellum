//! What an opponent did this turn, for [`super::Players::OpponentsWho`].

/// An action an opponent took this turn: "each opponent who cast a spell this turn" or
/// "each opponent who attacked with a creature this turn".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurnDeed {
    /// The opponent cast one or more spells this turn (see [CR 601.2]).
    ///
    /// [CR 601.2]: https://yawgatog.com/resources/magic-rules/#R6012
    CastASpell,
    /// The opponent declared one or more creatures as attackers this turn (see [CR 508.4]).
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    AttackedWithACreature,
}
