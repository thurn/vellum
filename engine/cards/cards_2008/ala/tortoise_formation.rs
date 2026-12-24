// Generated from the card store by `just card header`: notes go below the end marker.
//! Tortoise Formation {3}{U}
//! Instant
//!
//! Creatures you control gain shroud until end of turn. (They can't be the targets of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread 4945aeebb763, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TortoiseFormation
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::SHROUD)],
        Duration::EndOfTurn,
    ))])
    .card();
