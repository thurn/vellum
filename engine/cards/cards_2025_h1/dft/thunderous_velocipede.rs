// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderous Velocipede {1}{G}{G}
//! Artifact — Vehicle, 5/5
//!
//! Trample
//! Each other Vehicle and creature you control enters with an additional +1/+1 counter on it if its
//! mana value is 4 or less. Otherwise, it enters with three additional +1/+1 counters on it.
//! Crew 3
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_VEHICLE: Filter =
    Filter::AnyOf(&[Filter::Subtype(Subtype::Vehicle), creature()]);

pub static CARD: CardDef = Printed::ThunderousVelocipede
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[CREATURE_OR_VEHICLE, yours(), mana_value_at_most(4)]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[CREATURE_OR_VEHICLE, yours(), mana_value_at_least(5)]),
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        ))
        .in_paragraph_before(),
        Ability::crew(3),
    ])
    .card();
