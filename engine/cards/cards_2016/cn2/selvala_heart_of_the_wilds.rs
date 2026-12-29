// Generated from the card store by `just card header`: notes go below the end marker.
//! Selvala, Heart of the Wilds {1}{G}{G}
//! Legendary Creature — Elf Scout, 2/3
//!
//! Whenever another creature enters, its controller may draw a card if its power is greater than
//! each other creature's power.
//! {G}, {T}: Add X mana in any combination of colors, where X is the greatest power among creatures
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::SelvalaHeartOfTheWilds
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::Another(creature()),
                )
            },
        )
        .effect(&if_then(
            Condition::StrictlyGreatestPower(Objects::TriggeredOn),
            &may(THEIR_CONTROLLER, &draw(THEIR_CONTROLLER, 1)),
        )),
        Ability::mana_of(
            Cost::of(mana("{G}"), &[CostPart::TAP]),
            &[Term::any_combination(Amount::Greatest(
                Stat::Power,
                &permanents(creature_you_control()),
            ))],
        )
        .where_x(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Selvala offers a draw when an entrant has strictly greatest power")
            .battlefield(
                P0,
                &[
                    Card::SelvalaHeartOfTheWilds,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::HillGiant])
            .library(P0, &[Card::Forest; 2])
            .actions(&[
                ME.casts(Card::HillGiant),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Selvala offers no draw when an entrant ties for greatest power")
            .battlefield(
                P0,
                &[Card::SelvalaHeartOfTheWilds, Card::Forest, Card::Forest],
            )
            .hand(P0, &[Card::GrizzlyBears])
            .library(P0, &[Card::Forest; 2])
            .actions(&[
                ME.casts(Card::GrizzlyBears),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
