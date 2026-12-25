// Generated from the card store by `just card header`: notes go below the end marker.
//! Miner's Guidewing {W}
//! Creature — Bird, 1/1
//!
//! Flying, vigilance
//! When this creature dies, target creature you control explores. (Reveal the top card of your
//! library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that
//! creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 23f6161b9a87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinersGuidewing
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&explore(target()))])
    .card();
