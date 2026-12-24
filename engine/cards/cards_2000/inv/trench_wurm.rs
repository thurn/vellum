// Generated from the card store by `just card header`: notes go below the end marker.
//! Trench Wurm {3}{B}
//! Creature — Wurm, 3/3
//!
//! {2}{R}, {T}: Destroy target nonbasic land.
// End of the generated card header.
// Provisional (unread d61243390c44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrenchWurm
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
