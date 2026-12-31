// Generated from the card store by `just card header`: notes go below the end marker.
//! Powerleech {G}{G}
//! Enchantment
//!
//! Whenever an artifact an opponent controls becomes tapped or an opponent activates an artifact's
//! ability without {T} in its activation cost, you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ACTIVATES: Trigger =
    Trigger::activates_without_tap_of(Players::EachOpponent, Filter::Types(Types::ARTIFACT));

pub static CARD: CardDef = Printed::Powerleech
    .abilities(&[Ability::triggered(
        &const {
            Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .also(&ACTIVATES)
        },
    )
    .effect(&gain_life(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEECH: &str = Card::Powerleech;
    const ENGINE: &str = Card::DragonEngine;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("An opponent's activation without {T} gains 1 life")
            .interaction(&[ENGINE])
            .battlefield(P0, &[LEECH])
            .battlefield(P1, &[ENGINE, Card::Mountain, Card::Mountain])
            .actions(&[THEM.activates(ENGINE, 0), Resolve, ME.life(21)]),
        Scenario::setup()
            .titled("Your own activation and your own artifact tapping gain nothing")
            .interaction(&[ENGINE])
            .battlefield(P0, &[LEECH, ENGINE, Card::Mountain, Card::Mountain])
            .actions(&[
                ME.activates(ENGINE, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ENGINE),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
    ];
}
