// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbara Wright {1}{W}
//! Legendary Creature — Human Advisor, 1/3
//!
//! History Teacher — Sagas you control have read ahead. (As a Saga enters, choose a chapter and
//! start with that many lore counters. Skipped chapters don't trigger.)
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbaraWright
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Saga),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::READ_AHEAD)],
        }),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(0, "History Teacher")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BARBARA: &str = Card::BarbaraWright;
    const SAGA: &str = Card::UrzasSaga;

    pub const SCENARIOS: &[Scenario] = &[
        // The land is no spell, so the chapter is asked for as it is played. On chapter III it
        // searches at once, and is then sacrificed.
        Scenario::new("Barbara Wright has Urza's Saga start on a chapter as it is played")
            .interaction(&[SAGA, Card::MoxOpal])
            .battlefield(P0, &[BARBARA])
            .hand(P0, &[SAGA])
            .library(P0, &[Card::MoxOpal, Card::Island])
            .actions(&[
                ME.plays(SAGA),
                ME.starts_on_chapter(3),
                ME.counters(SAGA, CounterKind::Lore, 3),
                stack(1),
                Resolve,
                ME.picks_up_to(Card::MoxOpal),
                ME.controls(Card::MoxOpal, 1),
                ME.has(Zone::Graveyard, SAGA, 1),
            ]),
        Scenario::new("Barbara Wright gives an opponent's Saga nothing")
            .interaction(&[SAGA])
            .battlefield(P1, &[BARBARA])
            .hand(P0, &[SAGA])
            .actions(&[ME.plays(SAGA), ME.counters(SAGA, CounterKind::Lore, 1)]),
    ];
}
