// Generated from the card store by `just card header`: notes go below the end marker.
//! False Cure {B}{B}
//! Instant
//!
//! Until end of turn, whenever a player gains life, that player loses 2 life for each 1 life they
//! gained.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseCure
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(&Trigger::gains_life(Players::EachPlayer).until(Duration::EndOfTurn))
            .effect(&Effect::LoseLife {
                player: that_player(),
                amount: Amount::Times(2, &Amount::ThatMany),
            }),
    ])
    .card();
