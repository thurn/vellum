// Generated from the card store by `just card header`: notes go below the end marker.
//! Anje Falkenrath {1}{B}{R}
//! Legendary Creature — Vampire, 1/3
//!
//! Haste
//! {T}, Discard a card: Draw a card.
//! Whenever you discard a card, if it has madness, untap Anje Falkenrath.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnjeFalkenrath
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::discards(Players::You))
            .only_if(&Condition::Is(Objects::TriggeredOn, Filter::HasMadness))
            .effect(&Effect::Untap(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANJE: &str = Card::AnjeFalkenrath;
    const ROOTWALLA: &str = Card::BaskingRootwalla;
    const GORGER: &str = Card::FalkenrathGorger;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Discarding a card with madness for Anje's own cost untaps her")
            .interaction(&[ROOTWALLA])
            .battlefield(P0, &[ANJE])
            .hand(P0, &[ROOTWALLA])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                ME.activates(ANJE, 0),
                ME.tapped(ANJE, 1),
                // Her trigger is put on the stack first, so the Rootwalla is a permanent before it
                // resolves.
                ME.chooses(DecisionKind::TriggerOrder, ANJE),
                stack(3),
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(ROOTWALLA, 1),
                ME.tapped(ANJE, 1),
                Resolve,
                ME.tapped(ANJE, 0),
            ]),
        Scenario::new("Discarding a card without madness leaves Anje tapped")
            .battlefield(P0, &[ANJE])
            .hand(P0, &[ISLAND])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                ME.activates(ANJE, 0),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 1),
                ME.tapped(ANJE, 1),
            ]),
        Scenario::new("Madness that another permanent gives the card untaps Anje")
            .interaction(&[GORGER])
            .battlefield(P0, &[ANJE, GORGER])
            .hand(P0, &[GORGER])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                ME.activates(ANJE, 0),
                ME.chooses(DecisionKind::TriggerOrder, GORGER),
                Resolve,
                ME.tapped(ANJE, 0),
            ]),
    ];
}
