// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia, the Survivor {3}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! Lifelink
//! Noncreature spells your opponents cast cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 3aa5e562d19b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThaliaTheSurvivor
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachOpponent,
        Filter::Not(&Filter::Types(Types::CREATURE)),
        SpellCost::More(1),
    ))])
    .card();
