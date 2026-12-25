// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellwild Ouphe {1}{G}
//! Creature — Ouphe, 1/3
//!
//! Spells that target this creature cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 9a2180e42583, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellwildOuphe
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        targets_this(),
        SpellCost::Less(2),
    ))])
    .card();
