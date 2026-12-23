// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, A Lot to Learn {2}{G/W}
//! Legendary Creature — Human Avatar Ally, 3/2
//!
//! Aang has vigilance as long as there's a Lesson card in your graveyard.
//! Whenever another creature you control dies, put a +1/+1 counter on Aang.
// End of the generated card header.
// Phase draft e253ccfdef8d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AangALotToLearn
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Lesson),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
