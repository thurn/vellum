// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggressive Mining {3}{R}
//! Enchantment
//!
//! You can't play lands.
//! Sacrifice a land: Draw two cards. Activate only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AggressiveMining
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLands,
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .once_each_turn()
        .effect(&draw(you(), 2)),
    ])
    .card();
