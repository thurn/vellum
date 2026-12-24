// Generated from the card store by `just card header`: notes go below the end marker.
//! Gurmag Drowner {3}{U}
//! Creature — Snake Wizard, 2/4
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, look at the top four cards of your library. Put one of
//! them into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GurmagDrowner
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&dig_choose(
            you(),
            4,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
    ])
    .card();
