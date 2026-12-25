// Generated from the card store by `just card header`: notes go below the end marker.
//! Chains of Custody {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, exile target nonland permanent an opponent controls until this Aura
//! leaves the battlefield.
//! Enchanted creature has ward {2}. (Whenever it becomes the target of a spell or ability an
//! opponent controls, counter it unless that player pays {2}.)
// End of the generated card header.
// Provisional (unread 7b3c0e2669c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainsOfCustody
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
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
