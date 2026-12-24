// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastmaster Ascension {2}{G}
//! Enchantment
//!
//! Whenever a creature you control attacks, you may put a quest counter on this enchantment.
//! As long as this enchantment has seven or more quest counters on it, creatures you control get
//! +5/+5.
// End of the generated card header.
// Provisional (unread 8de579eb0b18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BeastmasterAscension
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(5, 5)],
        }),
    ])
    .card();
