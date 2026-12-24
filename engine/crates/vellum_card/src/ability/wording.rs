//! The marks that word an ability's text as its card does, where Oracle text words one
//! definition in two ways by the age of the card. No game reads any of them.

use super::{Ability, RECIPIENT_FIRST, WHERE_X};

/// How Oracle text joins an instruction to the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// "Draw a card. Scry 1."
    Stop,
    /// "Draw a card, then scry 1."
    Then,
    /// "Draw a card and lose 1 life."
    And,
    /// "Draw a card. Then scry 1."
    StopThen,
}

const SAYS_YOU: u16 = 1 << 10;
/// The five bits of the first two joins, a number in base [`CHOICES`] with the first join as
/// its low digit. A digit of zero leaves that join to the renderer. `Ability` has no room for
/// more bits.
const FIRST_JOIN: u32 = 11;
const CHOICES: u16 = 5;
const JOINS: usize = 2;
const ALL_JOINS: u16 = 0b1_1111 << FIRST_JOIN;

impl Ability {
    /// Declares that its card's rules text names "you" where the controller carries out an
    /// instruction, as "you draw a card and you lose 1 life" does. Changes the text only.
    #[must_use]
    pub const fn says_you(self) -> Ability {
        self.flagged(SAYS_YOU, true)
    }

    /// Declares how its card's rules text joins each instruction to the one before it, in the
    /// order the text says them, for up to two joins. Changes the text only.
    #[must_use]
    pub const fn joined(self, joins: &[Join]) -> Ability {
        assert!(joins.len() <= JOINS, "an ability records at most two joins");
        let mut code = 0;
        let mut n = joins.len();
        while n > 0 {
            n -= 1;
            code = code * CHOICES + joins[n] as u16 + 1;
        }
        Ability {
            flags: self.flags & !ALL_JOINS | code << FIRST_JOIN,
            ..self
        }
    }

    /// Whether its text names "you" ([`Ability::says_you`]).
    pub(crate) const fn names_you(&self) -> bool {
        self.flags & SAYS_YOU != 0
    }

    /// How its text makes the join at `n`, if it says ([`Ability::joined`]).
    pub(crate) const fn join(&self, n: usize) -> Option<Join> {
        if n >= JOINS {
            return None;
        }
        let mut code = (self.flags & ALL_JOINS) >> FIRST_JOIN;
        if n == 1 {
            code /= CHOICES;
        }
        match code % CHOICES {
            1 => Some(Join::Stop),
            2 => Some(Join::Then),
            3 => Some(Join::And),
            4 => Some(Join::StopThen),
            _ => None,
        }
    }

    /// The ability without the marks that change only its text, to compare what two
    /// definitions do.
    #[must_use]
    pub const fn without_wording(self) -> Ability {
        Ability {
            flags: self.flags & !(WHERE_X | RECIPIENT_FIRST | SAYS_YOU | ALL_JOINS),
            ..self
        }
    }
}
