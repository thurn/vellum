// Generated from the card store by `just card header`: notes go below the end marker.
//! Antagonism {3}{R}
//! Enchantment
//!
//! At the beginning of each player's end step, this enchantment deals 2 damage to that player
//! unless one of their opponents was dealt damage this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Antagonism
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&if_then(
            Condition::Not(&Condition::DealtDamageThisTurn(Players::EachOther(
                &Players::ThatPlayer,
            ))),
            &Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Fixed(2),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
