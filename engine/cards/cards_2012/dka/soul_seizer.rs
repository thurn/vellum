// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Seizer {3}{U}{U}
//! Creature — Spirit, 1/3
//!
//! Flying
//! When this creature deals combat damage to a player, you may transform it. If you do, attach it
//! to target creature that player controls.
//!
//! Ghastly Haunting
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SoulSeizer,
    PrintedShape::SoulSeizer,
    &[
        Printed::SoulSeizer
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::deals_damage(
                vellum_card::Subject::This,
                vellum_card::Dealing::Combat,
                vellum_card::DealtTo::Player,
            ))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::ThatPlayer),
            ])))
            .effect(&sequence(&[
                may(you(), &transform(this())),
                if_then(Condition::Did, &attach(this(), target())),
            ]))]),
        Printed::GhastlyHaunting.abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::Control],
            }),
        ]),
    ],
);
