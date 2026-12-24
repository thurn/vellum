// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Snarespinner {3}{G}
//! Creature — Spider, 1/4
//!
//! Reach (This creature can block creatures with flying.)
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! {2}{G}: Put a +1/+1 counter on target creature you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 6dd9296e4d58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopSnarespinner
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
