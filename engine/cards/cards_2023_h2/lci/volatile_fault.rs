// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Fault
//! Land — Cave
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. That player
//! may search their library for a basic land card, put it onto the battlefield, then shuffle. You
//! create a Treasure token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::VolatileFault
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[
                nonbasic_land(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                destroy(target()),
                may(
                    its_controller(),
                    &search(its_controller(), BASIC_LAND, Found::OntoBattlefield),
                ),
                create_tokens(you(), &TREASURE, 1),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);
