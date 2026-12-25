// Generated from the card store by `just card header`: notes go below the end marker.
//! Agency Coroner {4}{B}
//! Creature — Ogre Cleric, 3/6
//!
//! {2}{B}, Sacrifice another creature: Draw a card. If the sacrificed creature was suspected, draw
//! two cards instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgencyCoroner
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::sacrifice_another(creature())],
    ))
    .effect(&if_else(
        Condition::Is(Objects::Paid(CostAction::Sacrifice), Filter::Suspected),
        &draw(you(), 2),
        &draw(you(), 1),
    ))])
    .card();
