// Generated from the card store by `just card header`: notes go below the end marker.
//! Life's Legacy {1}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Draw cards equal to the sacrificed creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifesLegacy
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
