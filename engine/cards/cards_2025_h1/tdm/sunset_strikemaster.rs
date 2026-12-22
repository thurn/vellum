// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunset Strikemaster {1}{R}
//! Creature — Human Monk, 3/1
//!
//! {T}: Add {R}.
//! {2}{R}, {T}, Sacrifice this creature: It deals 6 damage to target creature with flying.
// End of the generated card header.
// Phase draft 1c9f801dfa48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsetStrikemaster
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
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
        }),
    ])
    .card();
