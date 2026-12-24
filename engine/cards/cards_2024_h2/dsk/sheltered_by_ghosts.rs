// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltered by Ghosts {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, exile target nonland permanent an opponent controls until this Aura
//! leaves the battlefield.
//! Enchanted creature gets +1/+0 and has lifelink and ward {2}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelteredByGhosts
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
