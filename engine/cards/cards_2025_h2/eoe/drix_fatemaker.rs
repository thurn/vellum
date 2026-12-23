// Generated from the card store by `just card header`: notes go below the end marker.
//! Drix Fatemaker {3}{G}
//! Creature — Drix Wizard, 3/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! Each creature you control with a +1/+1 counter on it has trample.
//! Warp {1}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrixFatemaker
    .abilities(&[
        when_enters(&add_counters(target(), CounterKind::PlusOne, 1))
            .target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                yours(),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .casting(&[CastingOption::Warp(mana("{1}{G}"))])
    .card();
