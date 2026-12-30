// Generated from the card store by `just card header`: notes go below the end marker.
//! Word of Blasting {1}{R}
//! Instant
//!
//! Destroy target Wall. It can't be regenerated. Word of Blasting deals damage equal to that Wall's
//! mana value to the Wall's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordOfBlasting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::DealDamage {
                to: Recipients::Players(controller_of(target())),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .card();
