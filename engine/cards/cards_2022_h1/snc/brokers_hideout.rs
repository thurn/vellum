// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Hideout
//! Land
//!
//! When this land enters, sacrifice it. When you do, search your library for a basic Forest,
//! Plains, or Island card, put it onto the battlefield tapped, then shuffle and you gain 1 life.
// End of the generated card header.
// Provisional (unread a2f93093a505, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokersHideout
    .abilities(&[
        when_enters(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 1),
        ]))
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And]),
        Ability::triggered(&Trigger::REFLEXIVE)
            .effect(&sequence(&[
                search(
                    you(),
                    Filter::All(&[
                        Filter::Supertypes(Supertypes::BASIC),
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Forest),
                            Filter::Subtype(Subtype::Plains),
                            Filter::Subtype(Subtype::Island),
                        ]),
                    ]),
                    Found::OntoBattlefieldTapped,
                ),
                gain_life(you(), 1),
            ]))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::And]),
    ])
    .card();
