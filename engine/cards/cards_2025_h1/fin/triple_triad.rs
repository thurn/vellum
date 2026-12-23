// Generated from the card store by `just card header`: notes go below the end marker.
//! Triple Triad {3}{R}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, each player exiles the top card of their library. Until end of
//! turn, you may play the card you own exiled this way and each other card exiled this way with
//! lesser mana value than it without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The card you own exiled this way.
const YOURS_EXILED: Objects = matching(&those(), Filter::Owned(&Players::You));

pub static CARD: CardDef = Printed::TripleTriad
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&Players::EachPlayer, 1)),
            permit_cast(
                you(),
                matching(
                    &those(),
                    Filter::AnyOf(&[
                        Filter::Owned(&Players::You),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::LessThan,
                            StatValue::Amount(&Amount::ManaValue(YOURS_EXILED)),
                        ),
                    ]),
                ),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().free(),
            ),
        ])),
    ])
    .card();
