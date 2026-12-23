// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbinger of the Hunt {3}{R}{G}
//! Creature — Dragon, 5/3
//!
//! Flying
//! {2}{R}: This creature deals 1 damage to each creature without flying.
//! {2}{G}: This creature deals 1 damage to each other creature with flying.
// End of the generated card header.
// Phase draft f484e8e253a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarbingerOfTheHunt
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        }),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
