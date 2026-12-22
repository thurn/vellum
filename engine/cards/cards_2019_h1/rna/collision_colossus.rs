// Generated from the card store by `just card header`: notes go below the end marker.
//! Collision {1}{R/G}
//! Instant
//!
//! Collision deals 6 damage to target creature with flying.
//!
//! Colossus {R}{G}
//! Instant
//!
//! Target creature gets +4/+2 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 9a03ec1c0822: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CollisionColossus,
    PrintedShape::Collision,
    &[
        Printed::Collision.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            })]),
        Printed::Colossus.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(4, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        )]),
    ],
);
