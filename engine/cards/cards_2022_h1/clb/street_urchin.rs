// Generated from the card store by `just card header`: notes go below the end marker.
//! Street Urchin {1}{R}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "{1}, Sacrifice another creature or an artifact: This creature
//! deals 1 damage to any target."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreetUrchin
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::All(&[creature(), Filter::ANOTHER]),
            Filter::Types(Types::ARTIFACT),
        ]))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
