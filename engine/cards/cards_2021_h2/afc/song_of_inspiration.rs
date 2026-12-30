// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Inspiration {3}{G}{G}
//! Instant
//!
//! Choose up to two target permanent cards in your graveyard. Roll a d20 and add the total mana
//! value of those cards.
//! 1—14 | Return those cards to your hand.
//! 15+ | Return those cards to your hand. You gain life equal to their total mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongOfInspiration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&Effect::roll_d_plus(
            20,
            Amount::ManaValue(target()),
            &[Effect::result_table(&[
                row(1, 14, &[return_to_hand(target())]),
                row_up(
                    15,
                    &[
                        return_to_hand(target()),
                        Effect::GainLife {
                            player: Players::You,
                            amount: Amount::ManaValue(target()),
                        },
                    ],
                ),
            ])],
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SONG: &str = Card::SongOfInspiration;
    const BEARS: &str = Card::GrizzlyBears;
    const COURSER: &str = Card::CentaurCourser;
    const FORESTS: &[&str] = &[Card::Forest; 5];

    pub const SCENARIOS: &[Scenario] = &[
        // The card exiled in response adds nothing to the roll or the life.
        Scenario::new("Song of Inspiration counts only the card still in the graveyard")
            .interaction(&[Card::ScavengingOoze])
            .battlefield(P0, FORESTS)
            .hand(P0, &[SONG])
            .graveyard(P0, &[BEARS, COURSER])
            .battlefield(P1, &[Card::ScavengingOoze, Card::Forest])
            .rolls(&[13])
            .actions(&[
                ME.casts(SONG),
                ME.target_count(2),
                ME.targets(BEARS),
                THEM.activates(Card::ScavengingOoze, 0),
                THEM.targets(COURSER),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.life(22),
            ]),
    ];
}
