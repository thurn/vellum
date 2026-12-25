// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Vindicator {W}{W}{W}{W}
//! Creature — Phyrexian Horror, 5/5
//!
//! Flying
//! If damage would be dealt to this creature, prevent that damage. When damage is prevented this
//! way, this creature deals that much damage to any other target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PhyrexianVindicator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_then(1)),
        // "When damage is prevented this way".
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target().other())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();
