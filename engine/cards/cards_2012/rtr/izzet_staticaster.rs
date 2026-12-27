// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Staticaster {1}{U}{R}
//! Creature — Human Wizard, 0/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Haste
//! {T}: This creature deals 1 damage to target creature and each other creature with the same name
//! as that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::SameNameAs(&THAT),
])));

pub static CARD: CardDef = Printed::IzzetStaticaster
    .keywords(Keywords::FLASH.union(Keywords::HASTE))
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::And(&THAT, &OTHERS)),
            amount: Amount::Fixed(1),
        })])
    .card();
