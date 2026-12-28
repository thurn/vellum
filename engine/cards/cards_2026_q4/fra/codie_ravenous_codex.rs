// Generated from the card store by `just card header`: notes go below the end marker.
//! Codie, Ravenous Codex {3}
//! Legendary Artifact Creature — Book Construct, 1/4
//!
//! Whenever you cast a prepared spell, copy it. You may choose new targets for the copy.
//! {W}{U}{B}{R}{G}, {T}: Each creature you control becomes prepared. (Only creatures with prepare
//! spells can become prepared.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CodieRavenousCodex
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, prepared()) })
            .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::activated(Cost::of(mana("{W}{U}{B}{R}{G}"), &[CostPart::TAP]))
            .effect(&prepare(permanents(creature_you_control()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::CodieRavenousCodex;
    const EATER: &str = "Adventurous Eater";
    const BITE: &str = "Have a Bite";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("Codie copies a prepare spell once, and no creature spell of its card")
            .interaction(&[Card::AdventurousEaterHaveABite])
            .battlefield(
                P0,
                &[SELF, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .hand(P0, &[Card::AdventurousEaterHaveABite])
            .actions(&[
                ME.casts(EATER),
                stack(1),
                Resolve,
                ME.casts_face(BITE, FaceIx::BACK),
                ME.targets(EATER),
                stack(2),
                Resolve,
                ME.targets(SELF),
                Resolve,
                ME.life(21),
                Resolve,
                ME.life(22),
                ME.counters(SELF, CounterKind::PlusOne, 1),
                ME.counters(EATER, CounterKind::PlusOne, 1),
            ]),
        Scenario::setup()
            .titled("Codie prepares each of your creatures that has a prepare spell")
            .interaction(&[Card::AdventurousEaterHaveABite])
            .battlefield(
                P0,
                &[
                    SELF,
                    Card::AdventurousEaterHaveABite,
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Card::AdventurousEaterHaveABite])
            .actions(&[
                ME.has(Zone::Exile, BITE, 0),
                ME.activates(SELF, 1),
                ME.tapped(SELF, 1),
                Resolve,
                ME.has_cards(Zone::Exile, 1),
                ME.has(Zone::Exile, BITE, 1),
                THEM.has(Zone::Exile, BITE, 0),
            ]),
    ];
}
