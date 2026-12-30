// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of Bretagard {2}{W}
//! Creature — Human Warrior, 1/1
//!
//! Whenever one or more cards are put into exile from your hand or a spell or ability you control
//! exiles one or more permanents from the battlefield, put that many +1/+1 counters on this
//! creature.
//! As long as this creature has five or more counters on it, it has flying and is an Angel in
//! addition to its other types.
//! As long as this creature has ten or more counters on it, it has indestructible and is a God in
//! addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn counters_at_least(n: u8) -> Condition {
    Condition::Compare(
        Amount::AllCounters(&Objects::This),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}
const FIVE_OR_MORE: Condition = counters_at_least(5);
const TEN_OR_MORE: Condition = counters_at_least(10);

pub static CARD: CardDef = Printed::HeroOfBretagard
    .abilities(&[
        Ability::triggered(&Trigger::exiled_from_hand_or_by_you()).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(FIVE_OR_MORE),
            modifications: &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Angel),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(TEN_OR_MORE),
            modifications: &[
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                Modification::AddSubtype(Subtype::God),
            ],
        }),
    ])
    .card();
