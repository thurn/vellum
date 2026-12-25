// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonscale General {3}{W}
//! Creature — Human Warrior, 2/3
//!
//! At the beginning of your end step, bolster X, where X is the number of tapped creatures you
//! control. (Choose a creature with the least toughness among creatures you control and put X +1/+1
//! counters on it.)
// End of the generated card header.
// Provisional (unread 8d9d80b994b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonscaleGeneral
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&Effect::Keyword(&KeywordEffect::Bolster {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Tapped,
                ]))),
            })),
    ])
    .card();
