// Generated from the card store by `just card header`: notes go below the end marker.
//! Restore with Empathy {2}{G}
//! Instant
//!
//! Return target permanent card from your graveyard to your hand. You gain 4 life.
// End of the generated card header.
// Phase draft b93e75fdc984: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestoreWithEmpathy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 4)]))])
    .card();
