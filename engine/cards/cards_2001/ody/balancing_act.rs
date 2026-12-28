// Generated from the card store by `just card header`: notes go below the end marker.
//! Balancing Act {2}{W}{W}
//! Sorcery
//!
//! Each player chooses a number of permanents they control equal to the number of permanents
//! controlled by the player who controls the fewest, then sacrifices the rest. Each player discards
//! cards the same way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalancingAct
    .abilities(&[Ability::spell().effect(&sequence(&[
        keep_amount_and_sacrifice_rest(
            Players::EachPlayer,
            Filter::Any,
            Amount::Fewest(Players::EachPlayer, &Amount::Count(&permanents(yours()))),
        ),
        keep_in_hand_and_discard_rest(
            Players::EachPlayer,
            Amount::Fewest(Players::EachPlayer, &Amount::Count(&hand_of(&you()))),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("both players come down to the fewest permanents and cards")
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Prop::Vanilla,
                    ],
                )
                .battlefield(P1, &[Card::Forest, Card::Mountain])
                .hand(P0, &[Card::BalancingAct, Card::Island, Card::Swamp])
                .hand(P1, &[Prop::Instant])
                .actions(&[
                    ME.casts(Card::BalancingAct),
                    Resolve,
                    ME.picks(Card::Plains),
                    ME.picks(Card::Plains),
                    ME.picks(Card::Island),
                    ME.controls(Card::Plains, 2),
                    ME.controls(Prop::Vanilla, 0),
                    THEM.controls(Card::Forest, 1),
                    ME.has_cards(Zone::Hand, 1),
                    THEM.has_cards(Zone::Hand, 1),
                ]),
        ];
}
