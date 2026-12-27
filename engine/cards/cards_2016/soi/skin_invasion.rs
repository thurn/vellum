// Generated from the card store by `just card header`: notes go below the end marker.
//! Skin Invasion {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature attacks each combat if able.
//! When enchanted creature dies, return this card to the battlefield transformed under your
//! control.
//!
//! Skin Shedder
//! Creature — Insect Horror, 3/4
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SkinInvasion,
    PrintedShape::SkinInvasion,
    &[
        Printed::SkinInvasion.abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustAttack(Objects::AttachedTo),
                when: When::AsUsual,
            }),
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::Dies,
                        vellum_card::Subject::AttachedTo,
                    )
                },
            )
            .effect(&return_transformed_under(this_card_in_graveyard(), you())),
        ]),
        Printed::SkinShedder,
    ],
);
