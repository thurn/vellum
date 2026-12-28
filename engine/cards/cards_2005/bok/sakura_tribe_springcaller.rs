// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakura-Tribe Springcaller {3}{G}
//! Creature — Snake Shaman, 2/4
//!
//! At the beginning of your upkeep, add {G}. Until end of turn, you don't lose this mana as steps
//! and phases end.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SakuraTribeSpringcaller
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&Effect::Mana(
            ManaGain::Kept {
                player: Players::You,
                color: ManaColor::Green,
                amount: Amount::Fixed(1),
                until: Duration::EndOfTurn,
            },
        )),
    ])
    .card();
