// Generated from the card store by `just card header`: notes go below the end marker.
//! Coat with Venom {B}
//! Instant
//!
//! Target creature gets +1/+2 and gains deathtouch until end of turn. (Any amount of damage it
//! deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread baf564ec9511, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoatWithVenom
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
