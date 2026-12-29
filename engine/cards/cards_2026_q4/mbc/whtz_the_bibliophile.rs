// Generated from the card store by `just card header`: notes go below the end marker.
//! Whtz, the Bibliophile {1}{W}{U}
//! Legendary Creature — Homunculus, 1/3
//!
//! Rulebreaker — A deck with this commander has no maximum deck size.
//! {3}, {T}: You draw a card and gain 1 life. This ability costs {3} less to activate if you had
//! 200 or more cards in your starting deck.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhtzTheBibliophile
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::NoMaximumDeckSize,
        )),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::If {
                condition: &Condition::StartingDeckAtLeast(200),
                then: &Amount::Fixed(3),
                otherwise: &Amount::Fixed(0),
            })
            .effect(&sequence(&[draw(you(), 1), gain_life(you(), 1)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHTZ: &str = Card::WhtzTheBibliophile;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("With 200 cards in the starting deck the ability costs only the tap")
            .battlefield(P0, &[WHTZ])
            .library(P0, &[Card::Island; 199])
            .actions(&[
                ME.can_activate(WHTZ, true),
                ME.activates(WHTZ, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(21),
            ]),
        Scenario::new("With 199 cards in the starting deck the ability costs three mana")
            .battlefield(P0, &[WHTZ, Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Island; 195])
            .actions(&[
                ME.activates(WHTZ, 1),
                ME.tapped(Card::Island, 3),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(21),
            ]),
        Scenario::new("With 100 cards in the starting deck three lands pay for the ability")
            .battlefield(P0, &[WHTZ, Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Island; 96])
            .actions(&[
                ME.activates(WHTZ, 1),
                ME.tapped(Card::Island, 3),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(21),
            ]),
    ];
}
