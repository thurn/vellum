// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow Day {4}{U}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
//! Draw two cards, then discard a card.
// End of the generated card header.
// Phase draft 76d233548f48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowDay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            sequence(&[Effect::Tap(target()), skip_next_untap(target())]),
            draw(you(), 2),
            discard(you(), 1),
        ]))])
    .card();
