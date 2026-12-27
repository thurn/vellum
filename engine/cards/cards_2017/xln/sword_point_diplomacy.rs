// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword-Point Diplomacy {2}{B}
//! Sorcery
//!
//! Reveal the top three cards of your library. For each of those cards, put that card into your
//! hand unless any opponent pays 3 life. Then exile the rest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordPointDiplomacy
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&you(), 3)),
        for_each_object(
            those(),
            &unless_any(
                &return_to_hand(Objects::Each),
                Players::EachOpponent,
                Cost::part(&CostPart::Life(3)),
            ),
        ),
        exile(Objects::LookedAt),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIPLOMACY: &str = Card::SwordPointDiplomacy;

    pub const SCENARIOS: &[Scenario] = &[
        // Each card is asked about on its own: the one paid for is exiled after the other two
        // are in hand. The three cards are alike because the engines ask about them in
        // different orders.
        Scenario::new("Sword-Point Diplomacy: one card paid for")
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[DIPLOMACY])
            .library(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Mountain],
            )
            .actions(&[
                ME.casts(DIPLOMACY),
                Resolve,
                THEM.yes(),
                THEM.no(),
                THEM.no(),
                THEM.life(17),
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Exile, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        // An opponent at 2 life can't pay 3, so no one is asked and every card goes to hand.
        // The library holds two cards, and both are revealed.
        Scenario::new("Sword-Point Diplomacy: opponent too low to pay, short library")
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[DIPLOMACY])
            .library(P0, &[Card::Plains, Card::Island])
            .life(P1, 2)
            .actions(&[
                ME.casts(DIPLOMACY),
                Resolve,
                THEM.life(2),
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Exile, 0),
            ]),
        // Each opponent in turn order is asked about a card until one pays. The first declines
        // the first card and the second pays for it. The first pays for the second card, so the
        // second is not asked about it. Both decline the third.
        Scenario::new("Sword-Point Diplomacy asks each opponent until one pays")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[DIPLOMACY])
            .library(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Mountain],
            )
            .actions(&[
                ME.casts(DIPLOMACY),
                Resolve,
                THEM.no(),
                Player(P2).yes(),
                THEM.yes(),
                THEM.no(),
                Player(P2).no(),
                THEM.life(17),
                Player(P2).life(17),
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Exile, 2),
            ]),
        // Ruling of September 29, 2017: "You choose the order to perform this process for the
        // cards". The last card revealed is asked about first and paid for. No choice is asked
        // for the one card left after the second.
        Scenario::new("Sword-Point Diplomacy: its controller orders the cards")
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[DIPLOMACY])
            .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .actions(&[
                ME.casts(DIPLOMACY),
                Resolve,
                ME.picks(Card::Mountain),
                THEM.yes(),
                ME.picks(Card::Island),
                THEM.no(),
                THEM.no(),
                THEM.life(17),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Exile, Card::Mountain, 1),
            ]),
    ];
}
