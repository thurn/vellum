// Generated from the card store by `just card header`: notes go below the end marker.
//! Joven {3}{R}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! {R}{R}{R}, {T}: Destroy target noncreature artifact.
// End of the generated card header.
// Provisional (unread 9d14f64c6df4, rulings, ui): `just set debt` says what is left to settle.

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
