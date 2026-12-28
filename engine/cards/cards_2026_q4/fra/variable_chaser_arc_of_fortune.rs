// Generated from the card store by `just card header`: notes go below the end marker.
//! Variable Chaser {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! Flying, prowess
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Arc of Fortune {2}{U}
//! Sorcery
//!
//! Each player may discard their hand and draw seven cards.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VariableChaserArcOfFortune,
    PrintedShape::VariableChaser,
    &[
        Printed::VariableChaser
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::prowess(),
                Ability::replacing(&Replacement::ENTERS_PREPARED),
            ]),
        Printed::ArcOfFortune
            .abilities(&[Ability::spell().effect(&for_each_player(
                each_player(),
                &may(
                    that_player(),
                    &sequence(&[
                        discard_cards(hand_of(&that_player())),
                        draw(that_player(), 7),
                    ]),
                ),
            ))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::VariableChaserArcOfFortune;
    const CHASER: &str = "Variable Chaser";
    const ARC: &str = "Arc of Fortune";
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;
    const THUG: &str = Card::GolgariThug;
    const TAMIYO: &str = Card::TamiyoCollectorOfTales;

    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[ISLAND; 7])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[FOREST; 9]);

    pub const SCENARIOS: &[Scenario] = &[
        // Both players answer before either discards, and a player with no hand may agree too.
        CAST.titled("Arc of Fortune asks both players before anyone discards or draws")
            .hand(P0, &[SELF])
            .hand(P1, &[FOREST, FOREST])
            .actions(&[
                ME.casts(CHASER),
                Resolve,
                ME.casts_face(ARC, FaceIx::BACK),
                // Prowess.
                Resolve,
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 9),
                THEM.yes(),
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 7),
                THEM.has(Zone::Graveyard, FOREST, 2),
            ]),
        CAST.titled("a player who declines Arc of Fortune keeps their hand")
            .hand(P0, &[SELF, ISLAND])
            .hand(P1, &[FOREST, FOREST])
            .actions(&[
                ME.casts(CHASER),
                Resolve,
                ME.casts_face(ARC, FaceIx::BACK),
                // Prowess.
                Resolve,
                Resolve,
                ME.yes(),
                THEM.no(),
                ME.has(Zone::Graveyard, ISLAND, 1),
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Library, 9),
            ]),
        // Tamiyo's ruling: "If that spell or ability gives you the option to sacrifice a permanent
        // or to discard a card, you can't take that option."
        CAST.titled("a player whom Arc of Fortune can't make discard isn't asked")
            .interaction(&[TAMIYO])
            .hand(P0, &[SELF])
            .hand(P1, &[FOREST, FOREST])
            .battlefield(P1, &[TAMIYO])
            .actions(&[
                ME.casts(CHASER),
                Resolve,
                ME.casts_face(ARC, FaceIx::BACK),
                // Prowess.
                Resolve,
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Library, 9),
            ]),
        // See CR 101.4: "Then the actions happen simultaneously." Golgari Thug asks whether to
        // dredge as the first player draws, when both hands have been discarded.
        CAST.titled("Arc of Fortune has both players discard before the first one draws")
            .interaction(&[THUG])
            .hand(P0, &[SELF, THUG])
            .hand(P1, &[FOREST, FOREST])
            .library(P0, &[ISLAND; 12])
            .actions(&[
                ME.casts(CHASER),
                Resolve,
                ME.casts_face(ARC, FaceIx::BACK),
                // Prowess.
                Resolve,
                Resolve,
                ME.yes(),
                THEM.yes(),
                ME.has(Zone::Graveyard, THUG, 1),
                THEM.has(Zone::Graveyard, FOREST, 2),
                THEM.has_cards(Zone::Hand, 0),
                ME.picks_up_to(THUG),
                ME.has(Zone::Hand, THUG, 1),
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 7),
            ]),
    ];
}
