// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Maiden {3}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X
//! is the number of cards in their hand minus 4.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronMaiden
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Difference(
                    &Amount::Count(&hand_of(&Players::ThatPlayer)),
                    &Amount::Fixed(4),
                ),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the opponent whose upkeep it is takes the damage")
                .seats(3)
                .battlefield(P0, &[Card::IronMaiden])
                .hand(
                    P1,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    advance_to(2, TurnStep::Draw),
                    ME.life(20),
                    THEM.life(18),
                    Player(P2).life(20),
                ]),
        ];
}
