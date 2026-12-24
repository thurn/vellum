// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Vault {4}
//! Artifact
//!
//! {5}, {T}, Exile this artifact: Exile all nonland permanents.
// End of the generated card header.
// Provisional (unread bf928b68932a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousVault
    .abilities(&[Ability::activated(Cost::of(
        mana("{5}"),
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .effect(&exile(permanents(Filter::Not(&Filter::Types(Types::LAND)))))])
    .card();
