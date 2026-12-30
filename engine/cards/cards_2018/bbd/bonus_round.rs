// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonus Round {1}{R}{R}
//! Sorcery
//!
//! Until end of turn, whenever a player casts an instant or sorcery spell, that player copies it
//! and may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonusRound
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::casts(Players::EachPlayer, instant_or_sorcery()).until(Duration::EndOfTurn),
        )
        .effect(&copy_spell_for(that_player(), Objects::TriggeredOn)),
    ])
    .card();
