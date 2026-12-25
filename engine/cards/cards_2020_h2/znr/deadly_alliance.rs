// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Alliance {4}{B}
//! Instant
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 919e671f065d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyAlliance
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
