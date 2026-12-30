// Generated from the card store by `just card header`: notes go below the end marker.
//! Dense Foliage {2}{G}
//! Enchantment
//!
//! Creatures can't be the targets of spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenseFoliage
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedBySpells {
            objects: permanents(Filter::Types(Types::CREATURE)),
            spells: Filter::Any,
        },
        when: When::Never,
    })])
    .card();
