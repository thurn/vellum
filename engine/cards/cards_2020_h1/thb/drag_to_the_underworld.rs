// Generated from the card store by `just card header`: notes go below the end marker.
//! Drag to the Underworld {2}{B}{B}
//! Instant
//!
//! This spell costs {X} less to cast, where X is your devotion to black. (Each {B} in the mana
//! costs of permanents you control counts toward your devotion to black.)
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread e056886d233d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragToTheUnderworld
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Devotion {
                players: Players::You,
                colors: Colors::BLACK,
            }),
        ))
        .on_the_stack()
        .where_x(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
    ])
    .card();
