// Generated from the card store by `just card header`: notes go below the end marker.
//! Put Away {2}{U}{U}
//! Instant
//!
//! Counter target spell. You may shuffle up to one target card from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutAway
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::spell(),
            TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Whose(&Players::You)),
        ])
        .effect(&sequence(&[
            counter(target()),
            may(you(), &shuffle_into(you(), nth_target(1))),
        ]))])
    .card();
