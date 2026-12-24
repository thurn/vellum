// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Cloak {2}{G}
//! Sorcery
//!
//! Green creatures you control gain forestwalk until end of turn. (They can't be blocked as long as
//! defending player controls a Forest.)
// End of the generated card header.
// Provisional (unread 2613b573c5a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesCloak
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        &[Modification::AddKeywords(Keywords::FORESTWALK)],
        Duration::EndOfTurn,
    ))])
    .card();
