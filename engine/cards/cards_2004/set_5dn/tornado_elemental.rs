// Generated from the card store by `just card header`: notes go below the end marker.
//! Tornado Elemental {5}{G}{G}
//! Creature — Elemental, 6/6
//!
//! When this creature enters, it deals 6 damage to each creature with flying.
//! You may have this creature assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Phase draft 278591806441: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TornadoElemental
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::Fixed(6),
        }),
        Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::AsThoughUnblocked,
        )),
    ])
    .card();
