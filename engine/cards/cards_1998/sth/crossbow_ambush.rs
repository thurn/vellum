// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossbow Ambush {G}
//! Instant
//!
//! Creatures you control gain reach until end of turn. (They can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 76fb881ed3de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrossbowAmbush
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::REACH)],
        Duration::EndOfTurn,
    ))])
    .card();
