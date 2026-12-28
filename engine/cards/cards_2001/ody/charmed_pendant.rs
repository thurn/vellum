// Generated from the card store by `just card header`: notes go below the end marker.
//! Charmed Pendant {4}
//! Artifact
//!
//! {T}, Mill a card: For each colored mana symbol in the milled card's mana cost, add one mana of
//! that color. (Activate only as an instant. For example, if the card's mana cost is {3}{U}{U}{B},
//! you add {U}{U}{B}.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Not a mana ability: its cost moves a card from the library (see CR 605.1a), so it uses the
// stack and is activated only with priority.
pub static CARD: CardDef = Printed::CharmedPendant
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Mill(1)]))
            .effect(&Effect::Keyword(&KeywordEffect::ManaOfMilledSymbols(you()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PENDANT: &str = Card::CharmedPendant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Charmed Pendant adds one mana for a hybrid symbol")
            .interaction(&[Card::KitchenFinks])
            .battlefield(P0, &[PENDANT])
            .hand(P0, &[Card::Forest])
            .library(P0, &[Card::KitchenFinks])
            .actions(&[
                ME.activates(PENDANT, 0),
                Resolve,
                ME.chooses_color(Colors::WHITE),
                ME.chooses_color(Colors::GREEN),
                ME.mana(ManaColor::Green, 1),
                ME.mana(ManaColor::White, 1),
            ]),
        Scenario::new("Charmed Pendant reads a milled card that was exiled instead")
            .interaction(&[Card::RestInPeace])
            .battlefield(P0, &[PENDANT, Card::RestInPeace])
            .hand(P0, &[Card::Forest])
            .library(P0, &[Card::Counterspell])
            .actions(&[
                ME.activates(PENDANT, 0),
                Resolve,
                ME.has(Zone::Exile, Card::Counterspell, 1),
                ME.mana(ManaColor::Blue, 2),
            ]),
    ];
}
