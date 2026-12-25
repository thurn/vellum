// Generated from the card store by `just card header`: notes go below the end marker.
//! Karok Wrangler {4}{G}
//! Creature — Elf Druid, 3/3
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on target
//! creature you control.
// End of the generated card header.
// Provisional (unread 2843bbed7fa5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarokWrangler
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
