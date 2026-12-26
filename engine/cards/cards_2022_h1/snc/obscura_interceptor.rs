// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscura Interceptor {1}{W}{U}{B}
//! Creature — Octopus Wizard, 3/1
//!
//! Flash
//! Lifelink
//! When this creature enters, it connives. When it connives this way, return up to one target spell
//! to its owner's hand. (To have a creature connive, draw a card, then discard a card. If you
//! discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObscuraInterceptor
    .keywords(Keywords::FLASH.union(Keywords::LIFELINK))
    .abilities(&[
        when_enters(&sequence(&[connives(this()), reflexive_always(1)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(TargetKind::Spell, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
