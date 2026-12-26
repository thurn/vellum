// Generated from the card store by `just card header`: notes go below the end marker.
//! Muscle Burst {1}{G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn, where X is 3 plus the number of cards named Muscle
//! Burst in all graveyards.
// End of the generated card header.
// Provisional (unread a6b967779302, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuscleBurst
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Plus(
                    3,
                    &Amount::Count(&Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::Named("Muscle Burst"),
                    }),
                ),
                &Amount::Plus(
                    3,
                    &Amount::Count(&Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::Named("Muscle Burst"),
                    }),
                ),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
