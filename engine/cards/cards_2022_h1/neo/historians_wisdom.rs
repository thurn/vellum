// Generated from the card store by `just card header`: notes go below the end marker.
//! Historian's Wisdom {2}{G}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! When this Aura enters, if enchanted permanent is a creature with the greatest power among
//! creatures on the battlefield, draw a card.
//! As long as enchanted permanent is a creature, it gets +2/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Enchanted permanent is a creature, and no creature on the battlefield has more power.
const ON_THE_GREATEST: Condition = Condition::Is(
    Objects::AttachedTo,
    Filter::All(&[
        creature(),
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtLeast,
            value: StatValue::Amount(&Amount::Greatest(Stat::Power, &permanents(creature()))),
        },
    ]),
);

pub static CARD: CardDef = Printed::HistoriansWisdom
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        when_enters(&draw(you(), 1)).only_if(&ON_THE_GREATEST),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(Objects::AttachedTo, creature())),
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
