// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Cloud {3}{R}{R}
//! Instant
//!
//! Destroy target creature. If a white creature dies this way, Cinder Cloud deals damage to that
//! creature's controller equal to the creature's power.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderCloud
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Colors(Colors::WHITE)),
            &sequence(&[
                destroy(target()),
                if_then(
                    Condition::Is(those(), Filter::InZone(Zone::Graveyard)),
                    &Effect::DealDamage {
                        to: Recipients::Players(controller_of(target())),
                        amount: Amount::Power(target()),
                    },
                ),
            ]),
            &destroy(target()),
        ))])
    .card();
