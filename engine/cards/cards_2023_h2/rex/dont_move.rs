// Generated from the card store by `just card header`: notes go below the end marker.
//! Don't Move {3}{W}{W}
//! Sorcery
//!
//! Destroy all tapped creatures. Until your next turn, whenever a creature becomes tapped, destroy
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DontMove
        .abilities(&[
            Ability::spell().effect(&sequence(&[
                destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Tapped,
                ]))),
                grant_trigger(1),
            ])),
            Ability::triggered(
                &const {
                    Trigger::becomes_tapped(vellum_card::Subject::A(Filter::Types(Types::CREATURE)))
                }
                .until(Duration::UntilYourNextTurn),
            )
            .effect(&destroy(that_card())),
        ])
        .card();
