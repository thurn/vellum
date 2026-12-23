// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncle Iroh {1}{R/G}{R/G}
//! Legendary Creature — Human Noble Ally, 4/2
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! Lesson spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncleIroh
    .abilities(&[
        firebending(1),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Lesson),
            SpellCost::Less(1),
        )),
    ])
    .card();
