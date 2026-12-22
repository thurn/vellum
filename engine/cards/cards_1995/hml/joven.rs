// Generated from the card store by `just card header`: notes go below the end marker.
//! Joven {3}{R}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! {R}{R}{R}, {T}: Destroy target noncreature artifact.
// End of the generated card header.
// Phase draft 9d14f64c6df4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Joven
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
