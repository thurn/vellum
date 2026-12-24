// Generated from the card store by `just card header`: notes go below the end marker.
//! Shauku's Minion {1}{B}{R}
//! Creature — Human Minion, 2/2
//!
//! {B}{R}, {T}: This creature deals 2 damage to target white creature.
// End of the generated card header.
// Provisional (unread 6b08699290b5, rulings, ui): `just set debt` says what is left to settle.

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
