// Generated from the card store by `just card header`: notes go below the end marker.
//! Farideh, Devil's Chosen {2}{U}{R}
//! Legendary Creature — Tiefling Warlock, 3/3
//!
//! Dark One's Own Luck — Whenever you roll one or more dice, Farideh gains flying and menace until
//! end of turn. If any of those results was 10 or higher, draw a card.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaridehDevilsChosen
    .flavor_words(&[FlavorWord::new(0, "Dark One's Own Luck")])
    .abilities(&[
        Ability::triggered(&Trigger::rolled_dice(Players::You)).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(
                    Keywords::FLYING.union(Keywords::MENACE),
                )],
                Duration::EndOfTurn,
            ),
            if_then(Condition::RolledAtLeast(10), &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FARIDEH: &str = Card::FaridehDevilsChosen;
    const DECK: &str = Card::TheDeckOfManyThings;

    pub const SCENARIOS: &[Scenario] = &[
        // Three cards in hand make a natural 12 a result of 9, which draws nothing.
        Scenario::new("Farideh reads the result after the hand is subtracted")
            .interaction(&[DECK])
            .rolls(&[12])
            .battlefield(P0, &[FARIDEH, DECK])
            .permanents(P0, &[Permanent::new(Card::Island); 2])
            .hand(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(DECK, 0),
                Resolve,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
            ]),
        Scenario::new("Farideh draws a card for a result of 10")
            .interaction(&[DECK])
            .rolls(&[10])
            .battlefield(P0, &[FARIDEH, DECK])
            .permanents(P0, &[Permanent::new(Card::Island); 2])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(DECK, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];
}
