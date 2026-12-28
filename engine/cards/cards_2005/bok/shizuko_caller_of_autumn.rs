// Generated from the card store by `just card header`: notes go below the end marker.
//! Shizuko, Caller of Autumn {1}{G}{G}
//! Legendary Creature — Snake Shaman, 2/3
//!
//! At the beginning of each player's upkeep, that player adds {G}{G}{G}. Until end of turn, they
//! don't lose this mana as steps and phases end.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShizukoCallerOfAutumn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::Mana(ManaGain::Kept {
                player: that_player(),
                color: ManaColor::Green,
                amount: Amount::Fixed(3),
                until: Duration::EndOfTurn,
            }),
        ),
    ])
    .card();
