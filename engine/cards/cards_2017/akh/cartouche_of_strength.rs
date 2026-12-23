// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartouche of Strength {2}{G}
//! Enchantment — Aura Cartouche
//!
//! Enchant creature you control
//! When this Aura enters, you may have enchanted creature fight target creature an opponent
//! controls. (Each deals damage equal to its power to the other.)
//! Enchanted creature gets +1/+1 and has trample.
// End of the generated card header.
// Phase draft 545c64c112b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CartoucheOfStrength
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&may(you(), &fight(Objects::AttachedTo, target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
