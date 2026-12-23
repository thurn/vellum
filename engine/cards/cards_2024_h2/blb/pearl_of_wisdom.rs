// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearl of Wisdom {2}{U}
//! Sorcery
//!
//! This spell costs {1} less to cast if you control an Otter.
//! Draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PearlOfWisdom
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Otter),
            yours(),
        ])))),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .card();
