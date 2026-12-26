// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Pickpocket {4}{U}
//! Creature — Octopus Rogue, 3/2
//!
//! When this creature enters, it connives. When it connives this way, return up to one target
//! nonland permanent to its owner's hand. (To have a creature connive, draw a card, then discard a
//! card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicPickpocket
    .abilities(&[
        when_enters(&sequence(&[connives(this()), reflexive_always(1)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, nonland()))
            .effect(&return_to_hand(target())),
    ])
    .card();
