// Generated from the card store by `just card header`: notes go below the end marker.
//! Svyelunite Temple
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {T}, Sacrifice this land: Add {U}{U}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SvyeluniteTemple
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Blue, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREASURE: Permanent = Permanent::token("Treasure Token");

    pub const SCENARIOS: &[Scenario] = &[
        // A card that both taps and sacrifices itself for mana once kept every Treasure in a
        // class of its own, so a payment searched every subset of twenty Treasures. Badgermole
        // Cub's extra mana for the Elves sends the payment down the path for such sources.
        Scenario::new("Twenty Treasures beside Svyelunite Temple pay for Craterhoof Behemoth")
            .interaction(&[
                Card::RagavanNimblePilferer,
                Card::BadgermoleCub,
                Card::LlanowarElves,
                Card::CraterhoofBehemoth,
            ])
            .battlefield(
                P0,
                &[
                    Card::SvyeluniteTemple,
                    Card::BadgermoleCub,
                    Card::LlanowarElves,
                ],
            )
            .permanents(P0, &[TREASURE; 20])
            // Ragavan makes the Treasures.
            .battlefield(P1, &[Card::RagavanNimblePilferer])
            .hand(P0, &[Card::CraterhoofBehemoth])
            .actions(&[
                ME.casts(Card::CraterhoofBehemoth),
                Action::Resolve,
                ME.controls(Card::CraterhoofBehemoth, 1),
            ]),
        Scenario::new("Svyelunite Temple alone pays for Lord of Atlantis")
            .interaction(&[Card::LordOfAtlantis])
            .battlefield(P0, &[Card::SvyeluniteTemple])
            .hand(P0, &[Card::LordOfAtlantis])
            .actions(&[
                ME.casts(Card::LordOfAtlantis),
                Action::Resolve,
                ME.controls(Card::LordOfAtlantis, 1),
                ME.has(Zone::Graveyard, Card::SvyeluniteTemple, 1),
            ]),
        // Dissolve's {1}{U}{U} from the Temple's {U}{U} and one of Mana Crypt's {C}{C}: the
        // sacrificed Temple must spend both its mana, and the Crypt the rest.
        Scenario::new("Svyelunite Temple and Mana Crypt pay for Dissolve")
            .interaction(&[Card::ManaCrypt, Card::Dissolve, Card::MotherOfRunes])
            .battlefield(P0, &[Card::SvyeluniteTemple, Card::ManaCrypt])
            .hand(P0, &[Card::Dissolve])
            .library(P0, &[Card::Island])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[Card::MotherOfRunes])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::MotherOfRunes),
                ME.casts(Card::Dissolve),
                Action::Resolve,
                // Scry 1: the Island stays on top.
                ME.done_picking(),
                THEM.has(Zone::Graveyard, Card::MotherOfRunes, 1),
                ME.has(Zone::Graveyard, Card::SvyeluniteTemple, 1),
            ]),
        Scenario::new(
            "Svyelunite Temple is sacrificed to the shared graveyard when tapped for two blue mana",
        )
        .shared_library(&[Card::Island])
        .interaction(&[Card::Dandan, Card::MemoryLapse])
        .battlefield(P0, &[Card::SvyeluniteTemple])
        .hand(P0, &[Card::MemoryLapse])
        .battlefield(P1, &[Card::Island, Card::Island])
        .hand(P1, &[Card::Dandan])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(Card::Dandan),
            ME.casts(Card::MemoryLapse),
            ME.has(Zone::Graveyard, Card::SvyeluniteTemple, 1),
            THEM.has(Zone::Graveyard, Card::SvyeluniteTemple, 1),
            ME.library_top(&[Card::Dandan]),
        ]),
    ];
}
