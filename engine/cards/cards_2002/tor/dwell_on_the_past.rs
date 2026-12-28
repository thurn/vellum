// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwell on the Past {G}
//! Sorcery
//!
//! Target player shuffles up to four target cards from their graveyard into their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwellOnThePast
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(4, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
        ])
        .effect(&shuffle_into(target_player(), nth_target(1)))])
    .card();
