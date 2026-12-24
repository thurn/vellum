// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Roads
//! Land
//!
//! This land enters tapped unless you control a Mount or Vehicle.
//! {T}: Add {G}.
//! {1}{G}, {T}, Sacrifice this land: Create a 1/1 colorless Pilot creature token with "This token
//! saddles Mounts and crews Vehicles as though its power were 2 greater." Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::PILOT;

pub static CARD: CardDef = Printed::WildRoads
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mount),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &PILOT, 1)),
    ])
    .card()
    .creating(&[&PILOT]);
