// Generated from the card store by `just card header`: notes go below the end marker.
//! Medomai the Ageless {4}{W}{U}
//! Legendary Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever Medomai deals combat damage to a player, take an extra turn after this one.
//! Medomai can't attack during extra turns.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MedomaiTheAgeless
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&extra_turn(you())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::IsExtraTurn),
    ])
    .card();
