// Generated from the card store by `just card header`: notes go below the end marker.
//! Asmodeus the Archfiend {4}{B}{B}
//! Legendary Creature — Devil God, 6/6
//!
//! Binding Contract — If you would draw a card, exile the top card of your library face down
//! instead.
//! {B}{B}{B}: Draw seven cards.
//! {B}: Return all cards exiled with Asmodeus to their owner's hand and you lose that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AsmodeusTheArchfiend
    .abilities(&[
        // A draw from an empty library is replaced too, and exiles nothing.
        Ability::replacing(&Replacement::draws(Players::You)).effect(&Effect::Keyword(
            &KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinked(top_of_library(
                &you(),
                1,
            ))),
        )),
        Ability::activated(Cost::mana(mana("{B}{B}{B}"))).effect(&draw(you(), 7)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&sequence(&[
            return_to_hand(exiled_with_this()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Binding Contract")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASMODEUS: &str = Card::AsmodeusTheArchfiend;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Asmodeus exiles seven cards and returns them for seven life")
            .battlefield(
                P0,
                &[ASMODEUS, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .library(P0, &[Card::Forest; 9])
            .actions(&[
                ME.activates(ASMODEUS, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Exile, 7),
                ME.life(20),
                ME.activates(ASMODEUS, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 7),
                ME.has_cards(Zone::Exile, 0),
                ME.life(13),
            ]),
        Scenario::new("Asmodeus replaces draws from an empty library, so you do not lose")
            .battlefield(
                P0,
                &[ASMODEUS, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .library(P0, &[Card::Forest; 2])
            .actions(&[
                ME.activates(ASMODEUS, 1),
                Resolve,
                ME.has_cards(Zone::Exile, 2),
                ME.activates(ASMODEUS, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.life(18),
            ]),
    ];
}
