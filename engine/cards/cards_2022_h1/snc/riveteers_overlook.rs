// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Overlook
//! Land
//!
//! When this land enters, sacrifice it. When you do, search your library for a basic Swamp,
//! Mountain, or Forest card, put it onto the battlefield tapped, then shuffle and you gain 1 life.
// End of the generated card header.
// Provisional (unread 476688e4faf3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiveteersOverlook
    .abilities(&[
        when_enters(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Subtype(Subtype::Forest),
                    ]),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop, Join::And])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).joined(&[Join::Stop, Join::And]),
    ])
    .card();
