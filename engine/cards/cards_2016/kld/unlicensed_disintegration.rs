// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlicensed Disintegration {1}{B}{R}
//! Instant
//!
//! Destroy target creature. If you control an artifact, Unlicensed Disintegration deals 3 damage to
//! that creature's controller.
// End of the generated card header.
// Provisional (unread 7a59617a676e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlicensedDisintegration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &deal_damage_to(controller_of(target()), 3),
            ),
        ]))])
    .card();
