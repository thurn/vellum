// Generated from the card store by `just card header`: notes go below the end marker.
//! Meltstrider's Resolve {G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, enchanted creature fights up to one target creature an opponent controls.
//! (Each deals damage equal to its power to the other.)
//! Enchanted creature gets +0/+2 and can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeltstridersResolve
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&fight(Objects::AttachedTo, target())).target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::rule_change(&blocked_by(Objects::AttachedTo, BlockedBy::AtMost(1))),
    ])
    .card();
