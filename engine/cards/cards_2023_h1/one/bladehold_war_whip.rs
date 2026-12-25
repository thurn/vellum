// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladehold War-Whip {1}{R}{W}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equip abilities you activate of other Equipment cost {1} less to activate.
//! Equipped creature has double strike.
//! Equip {3}{R}{W}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::BladeholdWarWhip
    .abilities(&[
        for_mirrodin(),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Others(Filter::Subtype(Subtype::Equipment)),
                mana_abilities: false,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: None,
            },
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::equip(mana("{3}{R}{W}")),
    ])
    .card()
    .creating(&[&REBEL]);
