// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Asylum {2}{W}{W}
//! Enchantment
//!
//! Creatures and lands you control have shroud. (They can't be the targets of spells or abilities.)
//! When a creature you control attacks, sacrifice this enchantment.
// End of the generated card header.
// Provisional (unread cf4b84df8e91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SpiritualAsylum
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sacrifice(this())),
    ])
    .card();
