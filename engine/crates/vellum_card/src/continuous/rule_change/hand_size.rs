//! What a rule change makes of a maximum hand size ([`HandSize`]).

/// How a continuous effect changes the hand limit (see [CR 402.2]): "Each player has a
/// maximum hand size, which is normally seven cards."
///
/// [CR 402.2]: https://yawgatog.com/resources/magic-rules/#R4022
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandSize {
    /// An increase or reduction, as on Trusted Advisor and Thought Devourer.
    Plus(i8),
    /// A new limit, as on Recycle and Null Profusion.
    Set(u8),
}
