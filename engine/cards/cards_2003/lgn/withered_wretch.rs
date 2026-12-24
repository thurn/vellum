// Generated from the card store by `just card header`: notes go below the end marker.
//! Withered Wretch {B}{B}
//! Creature — Zombie Cleric, 2/2
//!
//! {1}: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread 95162773bb18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheredWretch
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .card();
