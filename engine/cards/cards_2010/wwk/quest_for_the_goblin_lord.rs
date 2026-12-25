// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for the Goblin Lord {R}
//! Enchantment
//!
//! Whenever a Goblin you control enters, you may put a quest counter on this enchantment.
//! As long as this enchantment has five or more quest counters on it, creatures you control get
//! +2/+0.
// End of the generated card header.
// Provisional (unread a998238faf42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::QuestForTheGoblinLord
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
                Amount::Fixed(5),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
