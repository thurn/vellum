// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightclimb Pathway
//! Land
//!
//! {T}: Add {W}.
//!
//! Grimclimb Pathway
//! Land
//!
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BrightclimbPathway,
    PrintedShape::BrightclimbPathway,
    &[
        Printed::BrightclimbPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))]),
        Printed::GrimclimbPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRIGHTCLIMB: &str = Card::BrightclimbPathway;
    const GRIMCLIMB: &str = Card::GrimclimbPathway;
    const WHITE: &str = Card::SoldierOfThePantheon;
    const BLACK: &str = Card::Gravecrawler;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Brightclimb Pathway played as its front face makes white mana")
            .interaction(&[WHITE])
            .hand(P0, &[BRIGHTCLIMB, WHITE])
            .actions(&[
                ME.plays(BRIGHTCLIMB),
                ME.controls(BRIGHTCLIMB, 1),
                ME.controls(GRIMCLIMB, 0),
                ME.casts(WHITE),
                Resolve,
                ME.controls(WHITE, 1),
                ME.tapped(BRIGHTCLIMB, 1),
            ]),
        Scenario::new("Brightclimb Pathway played as Grimclimb Pathway makes black mana")
            .interaction(&[BLACK])
            .hand(P0, &[BRIGHTCLIMB, BLACK])
            .actions(&[
                ME.plays(GRIMCLIMB),
                ME.controls(GRIMCLIMB, 1),
                ME.controls(BRIGHTCLIMB, 0),
                ME.casts(BLACK),
                Resolve,
                ME.controls(BLACK, 1),
                ME.tapped(GRIMCLIMB, 1),
            ]),
    ];
}
