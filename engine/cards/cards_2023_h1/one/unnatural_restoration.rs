// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Restoration {1}{G}
//! Sorcery
//!
//! Return target permanent card from your graveyard to your hand. Proliferate. (Choose any number
//! of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 46acf409c376, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalRestoration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), Effect::Proliferate]))])
    .card();
