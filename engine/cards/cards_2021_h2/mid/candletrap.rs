// Generated from the card store by `just card header`: notes go below the end marker.
//! Candletrap {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has defender.
//! Prevent all combat damage that would be dealt by enchanted creature.
//! Coven — {2}{W}, Sacrifice this Aura: Exile enchanted creature. Activate only if you control
//! three or more creatures with different powers.
// End of the generated card header.
// Provisional (unread 39efe7256769, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::Candletrap
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEFENDER)],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .effect(&exile(Objects::AttachedTo)),
    ])
    .card();
