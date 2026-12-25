// Generated from the card store by `just card header`: notes go below the end marker.
//! Nasty End {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Draw two cards. If the sacrificed creature was legendary, draw three cards instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NastyEnd
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Is(
            Objects::Paid(CostAction::Sacrifice),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ),
        &draw(you(), 3),
        &draw(you(), 2),
    ))])
    .card();
