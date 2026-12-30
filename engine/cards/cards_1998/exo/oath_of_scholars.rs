// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Scholars {3}{U}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses target player who has more cards
//! in hand than they do and is their opponent. The first player may discard their hand and draw
//! three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards in a player's hand, read with that player as "you".
const CARDS_IN_HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));

pub static CARD: CardDef = Printed::OathOfScholars
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::opponent_of_carried_with_more(&CARDS_IN_HAND))
            .effect(&may(
                Players::ThatPlayer,
                &sequence(&[
                    discard_cards(hand_of(&Players::ThatPlayer)),
                    draw(Players::ThatPlayer, 3),
                ]),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OATH: &str = Card::OathOfScholars;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The upkeep player with fewer cards discards their hand and draws three")
            .battlefield(P0, &[OATH])
            .hand(P0, &[Card::Plains, Card::Plains])
            .hand(P1, &[ELK])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Graveyard, ELK, 1),
                // Three drawn by the Oath and one in the draw step.
                THEM.has(Zone::Hand, Card::Island, 4),
                ME.has(Zone::Hand, Card::Plains, 2),
            ]),
        Scenario::new("The upkeep player may keep their hand")
            .battlefield(P0, &[OATH])
            .hand(P0, &[Card::Plains, Card::Plains])
            .hand(P1, &[ELK])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Hand, ELK, 1),
            ]),
        Scenario::new("The upkeep player picks an opponent with more cards among three")
            .seats(3)
            .battlefield(P0, &[OATH])
            // Cards nobody can play, so that nothing is asked before the upkeep.
            .hand(P0, &[ELK])
            .hand(P2, &[ELK])
            .library(P0, &[ELK, ELK])
            .library(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                THEM.targets_player(Player(P2)),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Hand, Card::Island, 4),
            ]),
    ];
}
