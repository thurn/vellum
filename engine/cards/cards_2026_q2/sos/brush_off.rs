// Generated from the card store by `just card header`: notes go below the end marker.
//! Brush Off {2}{U}{U}
//! Instant
//!
//! This spell costs {1}{U} less to cast if it targets an instant or sorcery spell.
//! Counter target spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrushOff
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Stack,
                    filter: instant_or_sorcery(),
                }),
                only: false,
            },
            SpellCost::LessMana(&mana("{1}{U}")),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();
