// Generated from the card store by `just card header`: notes go below the end marker.
//! Lashknife {1}{W}
//! Enchantment — Aura
//!
//! If you control a Plains, you may tap an untapped creature you control rather than pay this
//! spell's mana cost.
//! Enchant creature
//! Enchanted creature has first strike.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lashknife
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Plains),
        ]))),
        ManaCost::NONE,
        &[CostPart::tap_n(creature(), 1)],
    )])
    .card();
