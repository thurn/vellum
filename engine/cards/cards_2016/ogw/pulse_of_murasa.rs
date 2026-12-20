// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of Murasa {2}{G}
//! Instant
//!
//! Return target creature or land card from a graveyard to its owner's hand. You gain 6 life.
// End of the generated card header.
// Phase draft 63124b223354: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseOfMurasa
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 6)]))])
    .card();
