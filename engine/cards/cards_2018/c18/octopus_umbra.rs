// Generated from the card store by `just card header`: notes go below the end marker.
//! Octopus Umbra {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has base power and toughness 8/8 and has "Whenever this creature attacks, you
//! may tap target creature with power 8 or less."
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread 55c935c8802e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OctopusUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                Modification::grant(0),
            ],
        }),
        Ability::umbra_armor(),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(8)]),
        ))
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
