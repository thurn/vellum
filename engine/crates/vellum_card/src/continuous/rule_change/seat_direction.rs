//! A direction around the table, which a rule about who may attack whom names.

/// Which way around the table "the nearest opponent" is counted from an attacking player's own seat
/// ([`crate::Governed::AttackNearest`]). The next player in turn order sits to a player's left (see
/// [CR 103.1]): "The game’s default turn order begins with the starting player and proceeds
/// clockwise."
///
/// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeatDirection {
    /// "Left": the opponent whose turn comes next.
    Left,
    /// "Right": the opponent whose turn comes last.
    Right,
}

impl SeatDirection {
    /// The word a card has for it.
    pub const fn word(self) -> &'static str {
        match self {
            SeatDirection::Left => "left",
            SeatDirection::Right => "right",
        }
    }
}
