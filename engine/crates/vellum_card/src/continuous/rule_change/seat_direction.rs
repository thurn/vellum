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
    /// “Each player may attack only the nearest opponent in the last chosen direction and
    /// planeswalkers controlled by that opponent”: the last [`crate::ChosenKind::Direction`] of the
    /// permanent whose static ability it is. Before its first choice the ability limits nothing.
    Chosen,
}

impl SeatDirection {
    /// The word a card has for it.
    pub const fn word(self) -> &'static str {
        match self {
            SeatDirection::Left => "left",
            SeatDirection::Right => "right",
            SeatDirection::Chosen => "last chosen direction",
        }
    }

    /// Where the nearest opponent is said to be: "to the left", "in the last chosen direction".
    pub const fn way(self) -> &'static str {
        match self {
            SeatDirection::Left => "to the left",
            SeatDirection::Right => "to the right",
            SeatDirection::Chosen => "in the last chosen direction",
        }
    }
}
