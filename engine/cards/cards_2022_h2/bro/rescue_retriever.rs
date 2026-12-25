// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue Retriever {3}{W}{W}
//! Creature — Dog Soldier, 3/3
//!
//! Flash
//! When this creature enters, put a +1/+1 counter on each other Soldier you control.
//! Prevent all damage that would be dealt to other attacking Soldiers you control.
// End of the generated card header.
// Provisional (unread f461083012e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::RescueRetriever
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Soldier),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::Other(&permanents(
                    Filter::All(&[
                        Filter::Subtype(Subtype::Soldier),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ]),
                )))),
                combat: None,
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
