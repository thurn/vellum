// Generated from the card store by `just card header`: notes go below the end marker.
//! Miraculous Recovery {4}{W}
//! Instant
//!
//! Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft 1c4f3682086d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiraculousRecovery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            add_counters(those(), CounterKind::PlusOne, 1),
        ]))])
    .card();
