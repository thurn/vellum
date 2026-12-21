// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Coalflinger {1}{R}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! First strike
//! {R}, {T}: Attacking creatures gain first strike until end of turn.
// End of the generated card header.
// Phase draft e02010109035: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiCoalflinger
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
