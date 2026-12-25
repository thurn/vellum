// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandsteppe War Riders {3}{G}
//! Creature — Human Warrior, 4/4
//!
//! Trample
//! At the beginning of combat on your turn, bolster X, where X is the number of differently named
//! artifact tokens you control. (Choose a creature with the least toughness among creatures you
//! control and put X +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread 31bb0b203a0e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandsteppeWarRiders
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .effect(&Effect::Keyword(&KeywordEffect::Bolster {
                player: you(),
                count: Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::Token,
                    ])),
                ),
            })),
    ])
    .card();
