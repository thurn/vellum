// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockslide Sorcerer {3}{R}
//! Creature — Human Wizard Sorcerer, 3/3
//!
//! Whenever you cast an instant, sorcery, or Wizard spell, this creature deals 1 damage to any
//! target.
// End of the generated card header.
// Provisional (unread e51e7166f4c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
            Filter::Subtype(Subtype::Wizard),
        ])
    },
);

pub static CARD: CardDef = Printed::RockslideSorcerer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
