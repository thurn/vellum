// Generated from the card store by `just card header`: notes go below the end marker.
//! Geistcatcher's Rig {6}
//! Artifact Creature — Construct, 4/5
//!
//! When this creature enters, you may have it deal 4 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 4d92ff42592a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeistcatchersRig
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
        ))])
    .card();
