// Generated from the card store by `just card header`: notes go below the end marker.
//! Avarice Totem {1}
//! Artifact
//!
//! {5}: Exchange control of this artifact and target nonland permanent.
// End of the generated card header.
// Provisional (unread 17928328bef8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvariceTotem
    .abilities(&[Ability::activated(Cost::mana(mana("{5}")))
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&exchange_control(this(), nth_target(0)))])
    .card();
