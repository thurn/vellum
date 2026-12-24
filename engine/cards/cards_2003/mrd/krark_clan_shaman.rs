// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Shaman {R}
//! Creature — Goblin Shaman, 1/1
//!
//! Sacrifice an artifact: This creature deals 1 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread 5ff2299518f5, rulings, ui): `just set debt` says what is left to settle.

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
