// Generated from the card store by `just card header`: notes go below the end marker.
//! Shauku's Minion {1}{B}{R}
//! Creature — Human Minion, 2/2
//!
//! {B}{R}, {T}: This creature deals 2 damage to target white creature.
// End of the generated card header.
// Phase draft 6b08699290b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaukusMinion
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
