// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowfeed {B}
//! Instant
//!
//! Exile target card from a graveyard. You gain 3 life.
// End of the generated card header.
// Provisional (unread 8a88e1791941, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shadowfeed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&sequence(&[exile(target()), gain_life(you(), 3)]))])
    .card();
