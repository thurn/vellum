//! A planeswalker's printed loyalty, a number or X.

use super::Face;

impl Face {
    /// A planeswalker's printed loyalty.
    #[must_use]
    pub const fn loyalty(self, loyalty: u8) -> Face {
        Face {
            loyalty: Some(loyalty),
            ..self
        }
    }

    /// A planeswalker's printed loyalty of X, as Nissa, Steward of Elements' is: it enters with
    /// as many loyalty counters as the X of its spell, and none if no spell became it
    /// ([CR 306.5b], see CR 107.3m).
    ///
    /// [CR 306.5b]: https://yawgatog.com/resources/magic-rules/#R3065b
    #[must_use]
    pub const fn loyalty_x(self) -> Face {
        Face {
            loyalty_x: true,
            ..self
        }
    }
}
