// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Excavation {3}{U}
//! Sorcery
//!
//! Return up to two target cards with cycling from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredExcavation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::HasCycling, Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
