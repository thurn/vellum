// Generated from the card store by `just card header`: notes go below the end marker.
//! Body Dropper {B}{R}
//! Creature — Devil Warrior, 2/2
//!
//! Whenever you sacrifice another creature, put a +1/+1 counter on this creature.
//! {B}{R}, Sacrifice another creature: This creature gains menace until end of turn. (It can't be
//! blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 1df9a911bbc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodyDropper
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{B}{R}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
