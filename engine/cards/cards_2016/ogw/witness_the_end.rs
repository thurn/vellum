// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness the End {3}{B}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Target opponent exiles two cards from their hand and loses 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitnessTheEnd
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_cards_among(target_player(), hand_of(&target_player()), 2),
            exile(those()),
            lose_life(target_player(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WITNESS: &str = Card::WitnessTheEnd;

    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp; 4])
        .hand(P0, &[WITNESS]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("the opponent chooses two of three cards, and none is discarded")
            .interaction(&[Card::Megrim])
            .battlefield(
                P0,
                &[
                    Card::Megrim,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P1, &[Card::Island, Card::Plains, Card::Forest])
            .actions(&[
                ME.casts(WITNESS),
                Resolve,
                THEM.picks(Card::Island),
                THEM.picks(Card::Forest),
                THEM.has(Zone::Exile, Card::Island, 1),
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Hand, Card::Plains, 1),
                stack(0),
                THEM.life(18),
                ME.life(20),
            ]),
        CAST.titled("the only card in hand is exiled")
            .hand(P1, &[Card::Island])
            .actions(&[
                ME.casts(WITNESS),
                Resolve,
                THEM.has(Zone::Exile, Card::Island, 1),
                THEM.life(18),
            ]),
        CAST.titled("an opponent with no cards in hand still loses 2 life")
            .actions(&[
                ME.casts(WITNESS),
                Resolve,
                THEM.has_cards(Zone::Exile, 0),
                THEM.life(18),
            ]),
    ];
}
