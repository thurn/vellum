// Generated from the card store by `just card header`: notes go below the end marker.
//! Alexander, Ship's Fool {3}{R}{W}
//! Legendary Creature — Klingon Human, 3/5
//!
//! Vigilance, haste
//! {T}: Each player reveals the top card of their library, then draws a card. Alexander deals X
//! damage to a random opponent, where X is the greatest mana value among cards revealed this way.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlexanderShipsFool
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        reveal(top_of_library(&each_player(), 1)),
        // Found before the draw, which makes each revealed card a new object (see CR 400.7).
        with_saved_count(
            &Amount::Greatest(Stat::ManaValue, &Objects::RevealedBy(&Players::EachPlayer)),
            &sequence(&[
                draw(each_player(), 1),
                Effect::DealDamage {
                    to: Recipients::RandomOpponent,
                    amount: Amount::Carried,
                },
            ]),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALEXANDER: &str = Card::AlexanderShipsFool;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent's card has the greater mana value, and both cards have been drawn by then.
        Scenario::new("Alexander deals the greatest mana value revealed, read before the draw")
            .battlefield(P0, &[ALEXANDER])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Prop::Planeswalker, Card::Island])
            .actions(&[
                ME.activates(ALEXANDER, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.has(Zone::Hand, Prop::Planeswalker, 1),
                ME.life(20),
                THEM.life(16),
            ]),
    ];
}
