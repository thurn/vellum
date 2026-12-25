// Generated from the card store by `just card header`: notes go below the end marker.
//! Asinine Antics {2}{U}{U}
//! Sorcery
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it.
//! For each creature your opponents control, create a Cursed Role token attached to that creature.
//! (If you control another Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CURSED_ROLE, create_role};

const THEIR_CREATURES: Objects = permanents_controlled_by(&Players::EachOpponent, creature());

pub static CARD: CardDef = Printed::AsinineAntics
    .casting(&[CastingOption::AdditionalForFlash {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&for_each_object(
        THEIR_CREATURES,
        &Effect::Keyword(&create_role(&CURSED_ROLE, Objects::Each)),
    ))])
    .card()
    .creating(&[&CURSED_ROLE]);
