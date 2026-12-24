// Generated from the card store by `just card header`: notes go below the end marker.
//! Decision Paralysis {3}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
// End of the generated card header.
// Provisional (unread 362ef85eb1a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecisionParalysis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();
