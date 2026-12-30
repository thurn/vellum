// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacrifice {B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Add an amount of {B} equal to the sacrificed creature's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sacrifice
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Black,
        Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
    ))])
    .card();
