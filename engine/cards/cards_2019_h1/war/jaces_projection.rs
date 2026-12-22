// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Projection {2}{U}{U}
//! Creature — Wizard Illusion, 2/2
//!
//! Whenever you draw a card, put a +1/+1 counter on this creature.
//! {3}{U}: Put a loyalty counter on target Jace planeswalker.
// End of the generated card header.
// Phase draft 313a495a2884: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesProjection
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Jace),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Loyalty, 1)),
    ])
    .card();
