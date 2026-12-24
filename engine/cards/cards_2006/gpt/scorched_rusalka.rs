// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorched Rusalka {R}
//! Creature — Spirit, 1/1
//!
//! {R}, Sacrifice a creature: This creature deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread d1771a3240f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(1))])
    .card();
