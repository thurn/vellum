// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironfist Crusher {4}{W}
//! Creature — Human Soldier, 2/4
//!
//! This creature can block any number of creatures.
//! Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 94fb60c72d26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronfistCrusher
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAnyNumber(Objects::This),
        when: When::AsUsual,
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{W}")))])
    .card();
