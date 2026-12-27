//! What a rule change makes of a maximum hand size ([`HandSize`]).

use crate::effect::Amount;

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
    /// "Is equal to seven minus [amount]", never below 0 (see [CR 107.1b]), the amount read for
    /// the controller of the ability that says it as the hand size is asked for. Only a static
    /// ability says it: "each opponent's maximum hand size is equal to seven minus the number of
    /// those card types."
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    SevenMinus(&'static Amount),
    /// "Your maximum hand size is equal to [amount]": the maximum is set to the amount, never
    /// below 0 (see [CR 107.1b]), read for the controller of the ability that says it each time
    /// the hand size is asked for. Only a static ability says it. Midnight Oil.
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    SetTo(&'static Amount),
}
