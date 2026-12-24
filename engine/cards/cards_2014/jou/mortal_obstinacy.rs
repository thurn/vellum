// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortal Obstinacy {W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature gets +1/+1.
//! Whenever enchanted creature deals combat damage to a player, you may sacrifice this Aura. If you
//! do, destroy target enchantment.
// End of the generated card header.
// Provisional (unread 796cc8c79f6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MortalObstinacy
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &destroy(target())),
        ])),
    ])
    .card();
