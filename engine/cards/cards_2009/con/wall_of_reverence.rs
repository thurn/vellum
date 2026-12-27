// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Reverence {3}{W}
//! Creature — Spirit Wall, 1/6
//!
//! Defender, flying
//! At the beginning of your end step, you may gain life equal to the power of target creature you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfReverence
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&Effect::May {
                player: Players::You,
                effect: &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Power(target()),
                },
            }),
    ])
    .card();
