// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Reclamation {1}{G}
//! Instant
//!
//! Target player shuffles up to two target cards from their graveyard into their library.
//! Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanReclamation
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
        ])
        .effect(&shuffle_into(target_player(), nth_target(1)))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card();
