// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Fluxmage {2}{U}
//! Creature — Merfolk Wizard, 1/2
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! {1}{U}, {T}: Move a +1/+1 counter from this creature onto target creature.
// End of the generated card header.
// Provisional (unread 49fa8a891fae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicFluxmage
    .abilities(&[
        Ability::evolve(),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&move_counter(CounterKind::PlusOne, this(), target())),
    ])
    .card();
