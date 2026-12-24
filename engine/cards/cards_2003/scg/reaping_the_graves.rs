// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaping the Graves {2}{B}
//! Instant
//!
//! Return target creature card from your graveyard to your hand.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (unread 463ea8e4ed27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapingTheGraves
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::storm(),
    ])
    .card();
