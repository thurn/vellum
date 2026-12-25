// Generated from the card store by `just card header`: notes go below the end marker.
//! Artillery Blast {1}{W}
//! Instant
//!
//! Domain — Artillery Blast deals X damage to target tapped creature, where X is 1 plus the number
//! of basic land types among lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtilleryBlast
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(
                1,
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            ),
        })])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
