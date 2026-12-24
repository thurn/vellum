// Generated from the card store by `just card header`: notes go below the end marker.
//! Dripping Dead {4}{B}{B}
//! Creature — Zombie, 4/1
//!
//! This creature can't block.
//! Whenever this creature deals combat damage to a creature, destroy that creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread 05f9ea3671a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrippingDead
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&destroy_without_regeneration(that_card())),
    ])
    .card();
