// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorncaster Sliver {4}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have "Whenever this creature attacks, it deals 1 damage to any
//! target."
// End of the generated card header.
// Provisional (unread 7acdc0231c29, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThorncasterSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
