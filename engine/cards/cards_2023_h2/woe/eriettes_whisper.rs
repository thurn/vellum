// Generated from the card store by `just card header`: notes go below the end marker.
//! Eriette's Whisper {3}{B}
//! Sorcery
//!
//! Target opponent discards two cards. Create a Wicked Role token attached to up to one target
//! creature you control. (If you control another Role on it, put that one into the graveyard.
//! Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1
//! life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

pub static CARD: CardDef = Printed::EriettesWhisper
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
        ])
        .effect(&sequence(&[
            discard(target_player(), 2),
            Effect::Keyword(&create_role(&WICKED_ROLE, nth_target(1))),
        ]))])
    .card()
    .creating(&[&WICKED_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
