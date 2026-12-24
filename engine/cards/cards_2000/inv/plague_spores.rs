// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Spores {4}{B}{R}
//! Sorcery
//!
//! Destroy target nonblack creature and target land. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 124ab365466e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueSpores
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&destroy_without_regeneration(Objects::And(
            &target(),
            &nth_target(1),
        )))])
    .card();
