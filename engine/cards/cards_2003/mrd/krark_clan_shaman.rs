// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Shaman {R}
//! Creature — Goblin Shaman, 1/1
//!
//! Sacrifice an artifact: This creature deals 1 damage to each creature without flying.
// End of the generated card header.
// Phase draft 5ff2299518f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarkClanShaman
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
