// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthic Explorers {3}{U}
//! Creature — Merfolk Scout, 2/4
//!
//! {T}, Untap a tapped land an opponent controls: Add one mana of any type that land could produce.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: [Term; 1] = [Term::paid_could_produce()];

const LAND_OF_OPPONENT: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::BenthicExplorers
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[CostPart::TAP, CostPart::untap_n(LAND_OF_OPPONENT, 1)]),
        &TERMS,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXPLORERS: &str = Card::BenthicExplorers;

    /// A free creature spell in hand, so that its owner still has something to do and keeps the mana.
    const FREE: &str = Prop::ColorlessCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Scrubland could produce two types, so the player who untaps it chooses.
        Scenario::new("Benthic Explorers untaps an opponent's Scrubland for black mana")
            .interaction(&[Card::Scrubland])
            .battlefield(P0, &[EXPLORERS])
            .hand(P0, &[FREE])
            .permanents(P1, &[Permanent::new(Card::Scrubland).tapped()])
            .actions(&[
                ME.activates(EXPLORERS, 0),
                ME.chooses_color(Colors::BLACK),
                ME.mana(ManaColor::Black, 1),
                ME.mana(ManaColor::White, 0),
                ME.tapped(EXPLORERS, 1),
                THEM.tapped(Card::Scrubland, 0),
                THEM.controls(Card::Scrubland, 1),
            ]),
        Scenario::new("Benthic Explorers needs a tapped land of an opponent")
            .permanents(
                P0,
                &[
                    Permanent::new(EXPLORERS),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .hand(P0, &[FREE])
            .battlefield(P1, &[Card::Forest])
            .actions(&[ME.can_activate(EXPLORERS, false)]),
    ];
}
