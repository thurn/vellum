// Generated from the card store by `just card header`: notes go below the end marker.
//! Exterminatus {5}{W}{B}
//! Sorcery
//!
//! Nonland permanents your opponents control lose indestructible until end of turn.
//! Destroy all nonland permanents.
// End of the generated card header.
// Provisional (unread 0148fe4a86e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exterminatus
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        destroy(permanents(Filter::Not(&Filter::Types(Types::LAND)))),
    ]))])
    .card();
