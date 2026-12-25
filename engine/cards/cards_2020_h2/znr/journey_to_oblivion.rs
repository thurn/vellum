// Generated from the card store by `just card header`: notes go below the end marker.
//! Journey to Oblivion {4}{W}
//! Enchantment
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (unread b82e68684e7a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JourneyToOblivion
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
