// Generated from the card store by `just card header`: notes go below the end marker.
//! Guiding Voice {W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 0658b54bad4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidingVoice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            learn(),
        ]))])
    .card();
