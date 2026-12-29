// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydra Omnivore {4}{G}{G}
//! Creature — Hydra, 8/8
//!
//! Whenever this creature deals combat damage to an opponent, it deals that much damage to each
//! other opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other opponent": every one but the opponent dealt combat damage.
const EACH_OTHER_OPPONENT: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::HydraOmnivore
    .abilities(&[Ability::triggered(
        &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent),
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(EACH_OTHER_OPPONENT),
        amount: Amount::Carried,
    })])
    .card();
