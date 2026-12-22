// Generated from the card store by `just card header`: notes go below the end marker.
//! Make Disappear {1}{U}
//! Instant
//!
//! Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Phase draft 8de06a1519b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeDisappear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .casting(&[CastingOption::Casualty(1)])
    .card();
