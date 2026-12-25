// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Company {3}{W}
//! Creature — Human Soldier, 3/3
//!
//! Whenever you gain life, put two +1/+1 counters on this creature.
//! {3}{W}: Put a loyalty counter on target Gideon planeswalker.
// End of the generated card header.
// Provisional (unread b645683bb612, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonsCompany
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Gideon),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Loyalty, 1)),
    ])
    .card();
