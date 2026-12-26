// Generated from the card store by `just card header`: notes go below the end marker.
//! Razor Pendulum {4}
//! Artifact
//!
//! At the beginning of each player's end step, if that player has 5 or less life, this artifact
//! deals 2 damage to that player.
// End of the generated card header.
// Provisional (unread a084457f374a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorPendulum
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Life(Players::ThatPlayer),
                Comparison::AtMost,
                Amount::Fixed(5),
            ))
            .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();
