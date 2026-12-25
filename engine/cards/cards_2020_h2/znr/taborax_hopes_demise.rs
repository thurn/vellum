// Generated from the card store by `just card header`: notes go below the end marker.
//! Taborax, Hope's Demise {2}{B}
//! Legendary Creature — Demon Cleric, 2/2
//!
//! Flying
//! Taborax has lifelink as long as it has five or more +1/+1 counters on it.
//! Whenever another nontoken creature you control dies, put a +1/+1 counter on Taborax. If that
//! creature was a Cleric, you may draw a card. If you do, you lose 1 life.
// End of the generated card header.
// Provisional (unread f6176d094fe7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TaboraxHopesDemise
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Cleric)),
                &may(you(), &draw(you(), 1)),
            ),
            if_then(Condition::Did, &lose_life(you(), 1)),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1)
            .says_you_at(&[2])
            .joined(&[Join::Stop, Join::Stop])
            .refers(&[(1, Reference::That(ReferenceNoun::Creature))]),
    ])
    .card();
