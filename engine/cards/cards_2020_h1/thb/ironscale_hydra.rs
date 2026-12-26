// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironscale Hydra {3}{G}{G}
//! Creature — Hydra, 5/5
//!
//! If a creature would deal combat damage to this creature, prevent that damage and put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COMBAT_FROM_CREATURE: DamageMatch = DamageMatch {
    source: Filter::Types(Types::CREATURE),
    to: Some(Recipients::Permanents(Objects::This)),
    combat: Some(true),
};

static PREVENT: Replacement = Replacement::prevents_damage_matching_for_a_counter(
    &COMBAT_FROM_CREATURE,
    CounterKind::PlusOne,
);

pub static CARD: CardDef = Printed::IronscaleHydra
    .abilities(&[Ability::replacing(&PREVENT)])
    .card();
