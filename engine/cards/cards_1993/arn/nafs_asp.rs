// Generated from the card store by `just card header`: notes go below the end marker.
//! Nafs Asp {G}
//! Creature — Snake, 1/1
//!
//! Whenever this creature deals damage to a player, that player loses 1 life at the beginning of
//! their next draw step unless they pay {1} before that draw step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NafsAsp
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
            .effect(&delay_about(1, Players::ThatPlayer)),
        Ability::triggered(
            &Trigger::step(TurnStep::Draw, Players::ThatPlayer)
                .next()
                .cancelable_by(mana("{1}")),
        )
        .effect(&lose_life(Players::ThatPlayer, 1)),
    ])
    .card();
