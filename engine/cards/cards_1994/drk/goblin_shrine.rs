// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Shrine {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! As long as enchanted land is a basic Mountain, Goblin creatures get +1/+0.
//! When this Aura leaves the battlefield, it deals 1 damage to each Goblin creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GOBLINS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Goblin),
]));

pub static CARD: CardDef = Printed::GoblinShrine
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: GOBLINS,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::Subtype(Subtype::Mountain),
                ]),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::DealDamage {
            to: Recipients::Permanents(GOBLINS),
            amount: Amount::Fixed(1),
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
