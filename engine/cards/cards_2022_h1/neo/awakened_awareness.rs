// Generated from the card store by `just card header`: notes go below the end marker.
//! Awakened Awareness {X}{U}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! When this Aura enters, put X +1/+1 counters on enchanted permanent.
//! As long as enchanted permanent is a creature, it has base power and toughness 1/1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenedAwareness
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        when_enters(&Effect::AddCounters {
            objects: Objects::AttachedTo,
            kind: CounterKind::PlusOne,
            count: Amount::X,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(1),
                &Amount::Fixed(1),
            )],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
