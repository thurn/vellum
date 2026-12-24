// Generated from the card store by `just card header`: notes go below the end marker.
//! Wind Shear {2}{G}
//! Instant
//!
//! Attacking creatures with flying get -2/-2 and lose flying until end of turn.
// End of the generated card header.
// Provisional (unread 662a8cdb97dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindShear
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[
                Modification::ModifyPt(-2, -2),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
