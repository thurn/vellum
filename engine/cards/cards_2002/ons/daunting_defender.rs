// Generated from the card store by `just card header`: notes go below the end marker.
//! Daunting Defender {4}{W}
//! Creature — Human Cleric, 3/3
//!
//! If a source would deal damage to a Cleric creature you control, prevent 1 of that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOUR_CLERICS: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Cleric),
        Filter::Whose(&Players::You),
    ])))),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::DauntingDefender
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &TO_YOUR_CLERICS,
        1,
    ))])
    .card();
