// Generated from the card store by `just card header`: notes go below the end marker.
//! Repeat Offender {1}{B}
//! Creature — Human Assassin, 2/1
//!
//! {2}{B}: If this creature is suspected, put a +1/+1 counter on it. Otherwise, suspect it. (A
//! suspected creature has menace and can't block.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepeatOffender
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&if_else(
            Condition::Is(this(), Filter::Suspected),
            &add_counters(this(), CounterKind::PlusOne, 1),
            &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                this(),
            ))),
        )),
    ])
    .card();
