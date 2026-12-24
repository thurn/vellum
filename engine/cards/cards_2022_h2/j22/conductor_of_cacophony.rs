// Generated from the card store by `just card header`: notes go below the end marker.
//! Conductor of Cacophony {3}{B}
//! Creature — Demon, 2/1
//!
//! This creature enters with two +1/+1 counters on it.
//! {B}, Remove a +1/+1 counter from this creature: It deals 1 damage to each other creature and
//! each player.
// End of the generated card header.
// Phase draft 7ba5e72fc9b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConductorOfCacophony
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            ),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
