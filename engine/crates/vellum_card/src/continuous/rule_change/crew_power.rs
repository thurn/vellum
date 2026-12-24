//! What a creature counts as when it saddles or crews, when not its power ([`CrewPower`]).

/// What the creatures a [`super::Governed::CrewsWith`] names add to the total power that a saddle
/// or a crew cost asks for, in place of their power ([CR 702.122a]): "Crew N" means "Tap any
/// number of other untapped creatures you control with total power N or greater: This permanent
/// becomes an artifact creature until end of turn."
///
/// Several apply together ([CR 609.4a]): "If one 'as though' effect satisfies the requirements
/// for another 'as though' effect, then both effects will apply." So every
/// [`CrewPower::Plus`] is added, to the toughness where [`CrewPower::Toughness`] says so.
///
/// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
/// [CR 609.4a]: https://yawgatog.com/resources/magic-rules/#R6094a
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrewPower {
    /// "As though its power were N greater": Cloudspire Captain, the Pilot tokens of Aetherdrift.
    Plus(u8),
    /// "Using its toughness rather than its power": Interface Ace.
    Toughness,
}
