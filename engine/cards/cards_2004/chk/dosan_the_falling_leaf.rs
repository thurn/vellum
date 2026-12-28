// Generated from the card store by `just card header`: notes go below the end marker.
//! Dosan the Falling Leaf {1}{G}{G}
//! Legendary Creature — Human Monk, 2/2
//!
//! Players can cast spells only during their own turns.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DosanTheFallingLeaf
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(Filter::Any),
        when: When::OnlyOnOwnTurn,
    })])
    .card();
