// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Grasp {1}{B}
//! Instant
//!
//! Destroy target creature or planeswalker that's green or white. You gain 1 life.
// End of the generated card header.
// Provisional (unread f0eceef95fce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN.union(Colors::WHITE)),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Colors(Colors::GREEN.union(Colors::WHITE)),
                ]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 1)]))])
    .card();
