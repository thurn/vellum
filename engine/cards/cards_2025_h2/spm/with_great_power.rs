// Generated from the card store by `just card header`: notes go below the end marker.
//! With Great Power . . . {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature gets +2/+2 for each Aura and Equipment attached to it.
//! All damage that would be dealt to you is dealt to enchanted creature instead.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "+2 for each Aura and Equipment attached to it", With Great Power itself among them.
const PER_ATTACHED: Amount = Amount::Times(
    2,
    &Amount::Count(&permanents(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
        ]),
        Filter::AttachedTo(&Objects::AttachedTo),
    ]))),
);

pub static CARD: CardDef = Printed::WithGreatPower
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &PER_ATTACHED,
                &PER_ATTACHED,
                PtSigns::Plus,
            )],
        }),
        Ability::replacing(&Replacement::redirects_damage(
            Players::You,
            Objects::AttachedTo,
        )),
    ])
    .card();
