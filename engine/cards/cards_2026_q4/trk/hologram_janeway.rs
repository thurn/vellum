// Generated from the card store by `just card header`: notes go below the end marker.
//! Hologram Janeway {2}{W}
//! Legendary Artifact Creature — Illusion Officer, 3/3
//!
//! Whenever you attack while creatures you control have total power 8 or greater, put a +1/+1
//! counter on target creature.
// End of the generated card header.
// Provisional (unread 7b2b286dcb69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HologramJaneway
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .triggers_while(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
