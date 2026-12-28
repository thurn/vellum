// Generated from the card store by `just card header`: notes go below the end marker.
//! Clash of Elements {1}{U}{R}
//! Instant
//!
//! Choose target nonland permanent. Its owner may put it on top of their library. If they do, Clash
//! of Elements deals 2 damage to them. If they didn't put the card on top of their library, they
//! put it on the bottom.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PUT_ON_TOP: Effect = put_into_library(target(), LibraryPosition::Top);

pub static CARD: CardDef = Printed::ClashOfElements
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&sequence(&[
            may(owner_of(target()), &PUT_ON_TOP),
            if_else(
                Condition::Did,
                &deal_damage_to(owner_of(target()), 2),
                &put_into_library(target(), LibraryPosition::Bottom),
            ),
        ]))])
    .card();
