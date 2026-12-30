// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow Devil {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Enchanted creature has first strike as long as it's blocking and you control a snow land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowDevil
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::All(&[
                Condition::Is(Objects::AttachedTo, Filter::Blocking),
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::SNOW),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ])),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
