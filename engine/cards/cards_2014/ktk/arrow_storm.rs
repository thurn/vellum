// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrow Storm {3}{R}{R}
//! Sorcery
//!
//! Arrow Storm deals 4 damage to any target.
//! Raid — If you attacked this turn, instead Arrow Storm deals 5 damage to that permanent or player
//! and the damage can't be prevented.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrowStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::AttackedThisTurn(Players::You),
            &deal_unpreventable_damage_to_any_target(5),
            &deal_damage_to_any_target(4),
        ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Raid")])
    .card();
