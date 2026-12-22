// Generated from the card store by `just card header`: notes go below the end marker.
//! Twist Reality {1}{U}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell.
//! • Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face
//! down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana
//! cost if it's a creature card.)
// End of the generated card header.
// Phase draft 81dfd36e9df2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistReality
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&counter(target()), &[TargetSpec::spell()]),
            Mode::new(&manifest_dread(you()), &[]),
        ],
        spree: false,
    })])
    .card();
