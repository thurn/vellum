// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedlam {2}{R}{R}
//! Enchantment
//!
//! Creatures can't block.
// End of the generated card header.
// Provisional (unread 3d906302e755, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bedlam
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(permanents(Filter::Types(Types::CREATURE))),
        when: When::Never,
    })])
    .card();
