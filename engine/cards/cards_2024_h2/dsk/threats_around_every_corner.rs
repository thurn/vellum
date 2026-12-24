// Generated from the card store by `just card header`: notes go below the end marker.
//! Threats Around Every Corner {3}{G}
//! Enchantment
//!
//! When this enchantment enters, manifest dread.
//! Whenever a face-down permanent you control enters, search your library for a basic land card,
//! put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::FaceDown,
    ])),
);

pub static CARD: CardDef = Printed::ThreatsAroundEveryCorner
    .abilities(&[
        when_enters(&manifest_dread(you())),
        Ability::triggered(&TRIGGER_0).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
