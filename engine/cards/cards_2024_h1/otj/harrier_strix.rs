// Generated from the card store by `just card header`: notes go below the end marker.
//! Harrier Strix {U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, tap target permanent.
//! {2}{U}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft d399237c9675: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarrierStrix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
