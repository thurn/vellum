// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleeper Dart {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {T}, Sacrifice this artifact: Target creature doesn't untap during its controller's next untap
//! step.
// End of the generated card header.
// Phase draft fec56fd2a5b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleeperDart
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::creature())
            .effect(&skip_next_untap(target())),
    ])
    .card();
