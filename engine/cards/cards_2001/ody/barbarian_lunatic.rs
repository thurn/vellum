// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Lunatic {2}{R}
//! Creature — Human Barbarian, 2/1
//!
//! {2}{R}, Sacrifice this creature: It deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 0d748412b421: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianLunatic
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
