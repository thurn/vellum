// Generated from the card store by `just card header`: notes go below the end marker.
//! Chilling Grasp {2}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
//! Madness {3}{U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 7c4363bce75a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillingGrasp
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{U}"))])
    .card();
