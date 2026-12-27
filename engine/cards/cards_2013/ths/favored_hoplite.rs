// Generated from the card store by `just card header`: notes go below the end marker.
//! Favored Hoplite {W}
//! Creature — Human Soldier, 1/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature and prevent all damage that would be dealt to it this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FavoredHoplite
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                prevent_damage(
                    Recipients::Permanents(this()),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    false,
                ),
            ])),
    ])
    .card();
