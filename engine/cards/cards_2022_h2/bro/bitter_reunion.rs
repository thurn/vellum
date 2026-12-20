// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Reunion {1}{R}
//! Enchantment
//!
//! When this enchantment enters, you may discard a card. If you do, draw two cards.
//! {1}, Sacrifice this enchantment: Creatures you control gain haste until end of turn.
// End of the generated card header.
// Phase draft 06b23465d310: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterReunion
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
