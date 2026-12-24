// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Entryway {1}{W}
//! Enchantment — Room
//!
//! When you unlock this door, create a 1/1 white Glimmer enchantment creature token.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Elegant Rotunda {2}{W}
//! Enchantment — Room
//!
//! When you unlock this door, put a +1/+1 counter on each of up to two target creatures.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GLIMMER: CardDef = Token::GlimmerToken.card();

pub static CARD: CardDef = room(&doors(
    Card::GrandEntrywayElegantRotunda,
    &halves(
        Printed::GrandEntryway.abilities(&[when_unlocked(&create_tokens(you(), &GLIMMER, 1))]),
        Printed::ElegantRotunda.abilities(&[when_unlocked(&add_counters(
            target(),
            CounterKind::PlusOne,
            1,
        ))
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))]),
    ),
))
.creating(&[&GLIMMER]);
