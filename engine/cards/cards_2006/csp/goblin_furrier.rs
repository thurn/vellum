// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Furrier {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Prevent all damage that this creature would deal to snow creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_SNOW: DamageMatch = DamageMatch {
    source: Filter::OneOf(&Objects::This),
    to: Some(Recipients::Permanents(permanents(Filter::All(&[
        creature(),
        Filter::Supertypes(Supertypes::SNOW),
    ])))),
    combat: None,
};
pub static CARD: CardDef = Printed::GoblinFurrier
    .abilities(&[Ability::replacing(&Replacement::prevents_damage_matching(
        &TO_SNOW,
    ))])
    .card();
