// Generated from the card store by `just card header`: notes go below the end marker.
//! Impatience {2}{R}
//! Enchantment
//!
//! At the beginning of each player's end step, if that player didn't cast a spell this turn, this
//! enchantment deals 2 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Impatience
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
                Players::ThatPlayer,
                &Filter::Any,
            )))
            .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();
