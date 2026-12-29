// Generated from the card store by `just card header`: notes go below the end marker.
//! Dutiful Knowledge Seeker {2}{U}
//! Creature — Fox Spirit, 2/2
//!
//! Whenever one or more cards are put into a library from anywhere, put a +1/+1 counter on this
//! creature.
//! {3}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutifulKnowledgeSeeker
    .abilities(&[
        Ability::triggered(&const { Trigger::put_into_library(Filter::Any) })
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
