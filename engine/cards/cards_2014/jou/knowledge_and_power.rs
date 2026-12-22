// Generated from the card store by `just card header`: notes go below the end marker.
//! Knowledge and Power {4}{R}
//! Enchantment
//!
//! Whenever you scry, you may pay {2}. If you do, this enchantment deals 2 damage to any target.
// End of the generated card header.
// Phase draft f235d94e9a26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnowledgeAndPower
    .abilities(&[Ability::triggered(&Trigger::scries(Players::You))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &deal_damage_to_any_target(2)),
        ]))])
    .card();
