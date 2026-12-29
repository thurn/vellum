//! How a card in a graveyard arrived there this turn ([`super::Filter::GraveArrival`]).

/// Match this graveyard incarnation by its move this turn (see [CR 400.7], [CR 701.17a],
/// [CR 701.25a], [CR 701.9a]).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 701.17a]: https://yawgatog.com/resources/magic-rules/#R70117a
/// [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a
/// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GraveArrival {
    /// Put into a graveyard by you while surveilling this turn (see CR 701.25a). A card seen while
    /// surveilling, left on top of the library, and later milled does not match.
    Surveilled,
    /// Discarded or put into a graveyard from a library this turn (see CR 701.9a).
    DiscardedOrFromLibrary,
    /// Milled this turn, by anyone (see CR 701.17a). A card that surveil or another instruction that
    /// doesn't say "mill" put there from a library does not match. Raul, Trouble Shooter.
    Milled,
}
