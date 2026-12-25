// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabaretti Courtyard
//! Land
//!
//! When this land enters, sacrifice it. When you do, search your library for a basic Mountain,
//! Forest, or Plains card, put it onto the battlefield tapped, then shuffle and you gain 1 life.
// End of the generated card header.
// Provisional (unread 877b5217ece4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabarettiCourtyard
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
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Subtype(Subtype::Forest),
                        Filter::Subtype(Subtype::Plains),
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
