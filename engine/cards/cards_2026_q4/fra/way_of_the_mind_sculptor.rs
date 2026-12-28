// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Mind Sculptor {4}{U}
//! Legendary Enchantment
//!
//! When Way of the Mind Sculptor enters, empower Jace 5. (Put five loyalty counters on a Jace token
//! you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Whenever you activate a loyalty ability, if you removed two or more loyalty counters to activate
//! it, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayOfTheMindSculptor
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(5))),
        Ability::triggered(&Trigger::activates_loyalty(Players::You, Filter::Any))
            .only_if(&Condition::RemovedLoyaltyAtLeast(2))
            .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAY: &str = Card::WayOfTheMindSculptor;
    const TOKEN: &str = JACE_TOKEN.name;
    const ISLAND: &str = Card::Island;
    const CARTH: &str = Card::CarthTheLion;
    const SORIN: &str = Card::SorinSolemnVisitor;
    const UGIN: &str = Card::UginTheSpiritDragon;

    const JACE_WITH_THREE: Scenario = Scenario::setup()
        .battlefield(P0, &[WAY])
        .permanents(
            P0,
            &[Permanent::token(TOKEN).counters(CounterKind::Loyalty, 3)],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND]);

    pub const SCENARIOS: &[Scenario] = &[
        // The planeswalker has no loyalty left, and the card is drawn before its ability resolves.
        JACE_WITH_THREE
            .titled("Way of the Mind Sculptor draws a card as three loyalty counters are removed")
            .actions(&[
                ME.activates(TOKEN, 1),
                stack(2),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 1),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 2),
            ]),
        JACE_WITH_THREE
            .titled("Way of the Mind Sculptor draws no card as one loyalty counter is removed")
            .actions(&[ME.activates(TOKEN, 0), ME.has(Zone::Hand, ISLAND, 0)]),
        // CR 606.5: the added [+1] and the printed [-2] are one cost, which removes one counter.
        Scenario::new("Way of the Mind Sculptor counts what Carth the Lion adds to a loyalty cost")
            .interaction(&[CARTH, SORIN])
            .battlefield(P0, &[WAY, CARTH, SORIN])
            .library(P0, &[ISLAND, ISLAND])
            .actions(&[ME.activates(SORIN, 1), ME.has(Zone::Hand, ISLAND, 0)]),
        Scenario::new("Way of the Mind Sculptor draws a card for two counters removed as X")
            .interaction(&[UGIN])
            .battlefield(P0, &[WAY, UGIN])
            .library(P0, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(UGIN, 1),
                ME.x(2),
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
        Scenario::new("Way of the Mind Sculptor draws no card for one counter removed as X")
            .interaction(&[UGIN])
            .battlefield(P0, &[WAY, UGIN])
            .library(P0, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(UGIN, 1),
                ME.x(1),
                ME.has(Zone::Hand, ISLAND, 0),
            ]),
    ];
}
