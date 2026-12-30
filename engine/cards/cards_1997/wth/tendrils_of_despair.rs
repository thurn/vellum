// Generated from the card store by `just card header`: notes go below the end marker.
//! Tendrils of Despair {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Target opponent discards two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TendrilsOfDespair
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 2))])
    .card();
