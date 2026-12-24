// Generated from the card store by `just card header`: notes go below the end marker.
//! Maw of the Mire {4}{B}
//! Sorcery
//!
//! Destroy target land. You gain 4 life.
// End of the generated card header.
// Provisional (unread 60661cc639a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MawOfTheMire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .card();
