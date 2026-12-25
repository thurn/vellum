// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Dynamo {4}
//! Artifact
//!
//! {T}: Add {C}{C}{C}.
// End of the generated card header.
// Provisional (unread 2cf5498a1b0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranDynamo
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3))])
    .card();
