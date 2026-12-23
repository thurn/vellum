// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Kher Ridges {6}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! {1}{R}: This creature deals 2 damage to each creature without flying.
//! {5}{R}: This creature deals 6 damage to each other creature with flying.
// End of the generated card header.
// Phase draft 0919ef8f10dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfKherRidges
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(2),
        }),
        Ability::activated(Cost::mana(mana("{5}{R}"))).effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])))),
            amount: Amount::Fixed(6),
        }),
    ])
    .card();
