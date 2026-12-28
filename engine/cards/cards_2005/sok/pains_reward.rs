// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain's Reward {2}{B}
//! Sorcery
//!
//! Each player may bid life. You start the bidding with a bid of any number. In turn order, each
//! player may top the high bid. The bidding ends if the high bid stands. The high bidder loses life
//! equal to the high bid and draws four cards.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainsReward
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::BidLife),
        Effect::LoseLife {
            player: Players::Chosen,
            amount: Amount::ThatMany,
        },
        draw(Players::Chosen, 4),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REWARD: &str = Card::PainsReward;
    const LANDS: &[&str] = &[Card::Swamp; 3];
    const ISLANDS: &[&str] = &[Card::Island; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Pain's Reward goes to the player who tops the bid")
            .battlefield(P0, LANDS)
            .hand(P0, &[REWARD])
            .library(P1, ISLANDS)
            .actions(&[
                ME.casts(REWARD),
                Resolve,
                ME.chooses_number(2),
                THEM.chooses_number(5),
                ME.chooses_number(0),
                THEM.life(15),
                ME.life(20),
                // The four of the spell, and the card of their own draw step.
                THEM.has(Zone::Hand, Card::Island, 5),
            ]),
        Scenario::new("Pain's Reward stays with the first bid when the others pass")
            .battlefield(P0, LANDS)
            .hand(P0, &[REWARD])
            .library(P0, ISLANDS)
            .actions(&[
                ME.casts(REWARD),
                Resolve,
                ME.chooses_number(3),
                THEM.chooses_number(3),
                ME.life(17),
                THEM.life(20),
                ME.has_cards(Zone::Hand, 4),
            ]),
    ];
}
