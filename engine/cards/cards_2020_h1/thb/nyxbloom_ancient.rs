// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxbloom Ancient {4}{G}{G}{G}
//! Enchantment Creature — Elemental, 5/5
//!
//! Trample
//! If you tap a permanent for mana, it produces three times as much of that mana instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIPLE_MANA: ManaChange = ManaChange::Multiplies {
    tapped: Filter::Any,
    by: 3,
};

pub static CARD: CardDef = Printed::NyxbloomAncient
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::mana_change(&TRIPLE_MANA)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("tripled mana casts a second spell")
        .interaction(&["Chlorophant"])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                "Forest", "Forest", "Forest", "Forest", "Forest", "Forest", "Forest", "Forest",
            ],
        )
        .hand(P0, &["Nyxbloom Ancient", "Chlorophant"])
        .library(P0, &[Card::Island; 10])
        .library(P1, &[Card::Island; 10])
        .actions(&[
            Action::cast(P0, "Nyxbloom Ancient"),
            Action::pass(P0),
            Action::cast(P0, "Chlorophant"),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Nyxbloom Ancient",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Chlorophant",
                count: 1,
            }),
        ])];
}
