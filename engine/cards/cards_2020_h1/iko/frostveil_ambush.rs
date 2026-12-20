// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostveil Ambush {3}{U}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 5b28459938b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostveilAmbush
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::cycling(mana("{1}")),
    ])
    .card();
