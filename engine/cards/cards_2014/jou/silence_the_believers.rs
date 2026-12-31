// Generated from the card store by `just card header`: notes go below the end marker.
//! Silence the Believers {2}{B}{B}
//! Instant
//!
//! Strive — This spell costs {2}{B} more to cast for each target beyond the first.
//! Exile any number of target creatures and all Auras attached to them.
// End of the generated card header.
// Provisional (unread 951f564aa0df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilenceTheBelievers
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{B}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&exile(Objects::And(
                &target(),
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&target()),
                ])),
            ))),
    ])
    .card();
