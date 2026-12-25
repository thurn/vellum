// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolrac-Clan Crusher {3}{R}{G}
//! Creature — Ogre Warrior, 4/4
//!
//! {T}, Remove a +1/+1 counter from a creature you control: This creature deals 2 damage to any
//! target.
// End of the generated card header.
// Provisional (unread 0240dd00ae0d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolracClanCrusher
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::remove_counter_from(CounterKind::PlusOne, Filter::Types(Types::CREATURE)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
