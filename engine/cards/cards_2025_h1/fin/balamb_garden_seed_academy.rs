// Generated from the card store by `just card header`: notes go below the end marker.
//! Balamb Garden, SeeD Academy
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {5}{G}{U}, {T}: Transform this land. This ability costs {1} less to activate for each other Town
//! you control.
//!
//! Balamb Garden, Airborne
//! Legendary Artifact — Vehicle, 5/4
//!
//! Flying
//! Whenever Balamb Garden attacks, draw a card.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_TOWNS: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Town),
    yours(),
]))));

pub static CARD: CardDef = card_with_shape(
    Card::BalambGardenSeedAcademy,
    PrintedShape::BalambGardenSeedAcademy,
    &[
        Printed::BalambGardenSeedAcademy.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b01_0010,
                amount: 1,
            }),
            Ability::activated(Cost::of(mana("{5}{G}{U}"), &[CostPart::TAP]))
                .effect(&transform(this()))
                .costs_less_by(&OTHER_TOWNS),
        ]),
        Printed::BalambGardenAirborne
            .keywords(Keywords::FLYING)
            .abilities(&[whenever_attacks(&draw(you(), 1)), Ability::crew(1)]),
    ],
);
