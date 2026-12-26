// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbellow War Cry {5}{R}{R}{R}
//! Sorcery
//!
//! Search your library for up to four Minotaur creature cards with different names, put them onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbellowWarCry
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Minotaur),
        ]),
        count: Amount::Fixed(4),
        found: Found::DifferentNamesOntoBattlefield,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Deathbellow War Cry finds Minotaurs with different names, untapped")
                .interaction(&[Card::AnabaShaman, Card::TalruumChampion])
                .hand(P0, &[Card::DeathbellowWarCry])
                .battlefield(P0, &[Card::Mountain; 8])
                .library(
                    P0,
                    &[
                        Card::AnabaShaman,
                        Card::AnabaShaman,
                        Card::TalruumChampion,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(Card::DeathbellowWarCry),
                    Resolve,
                    ME.picks_up_to(Card::AnabaShaman),
                    ME.picks_up_to(Card::TalruumChampion),
                    ME.controls(Card::AnabaShaman, 1),
                    ME.controls(Card::TalruumChampion, 1),
                    ME.tapped(Card::AnabaShaman, 0),
                    ME.tapped(Card::TalruumChampion, 0),
                ]),
        ];
}
