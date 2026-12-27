// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbane Centaur {2}{G}
//! Creature — Centaur, 3/2
//!
//! Creatures you control can't be the targets of blue spells or abilities from blue sources.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellbaneCentaur
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::TargetedBySource(
            permanents(creature_you_control()),
            Filter::Colors(Colors::BLUE),
        ),
        when: When::Never,
    })])
    .card();
