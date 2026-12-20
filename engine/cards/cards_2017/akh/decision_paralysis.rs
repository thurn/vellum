// Generated from the card store by `just card header`: notes go below the end marker.
//! Decision Paralysis {3}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
// End of the generated card header.
// Phase draft 9503bb07651a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecisionParalysis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();
