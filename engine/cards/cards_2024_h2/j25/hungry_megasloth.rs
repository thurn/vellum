// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Megasloth {2}{G}
//! Creature — Sloth Beast, 3/3
//!
//! Reach (This creature can block creatures with flying.)
//! {2}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft dafbcffb6e11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungryMegasloth
    .keywords(Keywords::REACH)
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
