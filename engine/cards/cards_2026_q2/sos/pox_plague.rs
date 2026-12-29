// Generated from the card store by `just card header`: notes go below the end marker.
//! Pox Plague {B}{B}{B}{B}{B}
//! Sorcery
//!
//! Each player loses half their life, then discards half the cards in their hand, then sacrifices
//! half the permanents they control of their choice. Round down each time.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoxPlague
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Half {
                    of: &Amount::Life(Players::ThatPlayer),
                    round_up: false,
                },
            },
        ),
        Effect::Discard {
            player: each_player(),
            count: Amount::Half {
                of: &Amount::Count(&hand_of(&Players::ThatPlayer)),
                round_up: false,
            },
        },
        sacrifice_half(
            each_player(),
            Filter::Any,
            &Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, Filter::Any)),
            false,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Then]).refers(&[
        (0, Reference::The(ReferenceNoun::Card)),
        (1, Reference::The(ReferenceNoun::Permanent)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POX: &str = Card::PoxPlague;

    pub const SCENARIOS: &[Scenario] = &[
        // Three seats with odd numbers: each half is rounded down for each player on their own.
        Scenario::new("Pox Plague rounds each of three players' halves down")
            .seats(3)
            .life(P0, 19)
            .life(P1, 7)
            .life(P2, 1)
            .hand(P0, &[POX, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Card::Island])
            .battlefield(P0, &[Card::Swamp; 5])
            .battlefield(P1, &[Card::Forest; 3])
            .battlefield(P2, &[Card::Plains])
            .actions(&[
                ME.casts(POX),
                Resolve,
                ME.life(10),
                THEM.life(4),
                Player(P2).life(1),
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 1),
                ME.controls(Card::Swamp, 3),
                THEM.controls(Card::Forest, 2),
                Player(P2).controls(Card::Plains, 1),
            ]),
    ];
}
