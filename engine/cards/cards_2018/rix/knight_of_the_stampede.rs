// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Stampede {3}{G}
//! Creature — Human Knight, 2/4
//!
//! Dinosaur spells you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 58a51b11b39c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheStampede
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Dinosaur),
        SpellCost::Less(2),
    ))])
    .card();
