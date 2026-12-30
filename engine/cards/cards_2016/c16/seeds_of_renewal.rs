// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeds of Renewal {6}{G}
//! Sorcery
//!
//! Undaunted (This spell costs {1} less to cast for each opponent.)
//! Return up to two target cards from your graveyard to your hand. Exile Seeds of Renewal.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedsOfRenewal
    .abilities(&[
        Ability::undaunted(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&sequence(&[return_to_hand(target()), exile(this())])),
    ])
    .card();
