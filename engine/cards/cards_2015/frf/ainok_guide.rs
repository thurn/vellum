// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Guide {1}{G}
//! Creature — Dog Scout, 1/1
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Search your library for a basic land card, reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 854c4dbeabb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AinokGuide
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::RevealOnTopAfterShuffle,
                ),
                &[],
            ),
        ])),
    ])
    .card();
