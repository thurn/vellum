// Generated from the card store by `just card header`: notes go below the end marker.
//! Catti-brie of Mithral Hall {G}{W}
//! Legendary Creature — Human Archer, 2/2
//!
//! Reach, first strike
//! Whenever Catti-brie attacks, put a +1/+1 counter on it for each Equipment attached to it.
//! {1}, Remove all +1/+1 counters from Catti-brie: It deals X damage to target attacking or
//! blocking creature an opponent controls, where X is the number of counters removed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT_ON_HER: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::AttachedTo(&Objects::This),
])));

pub static CARD: CardDef = Printed::CattiBrieOfMithralHall
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: EQUIPMENT_ON_HER,
        }),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_all(CounterKind::PlusOne)],
        ))
        .where_x()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Paid(PaidAmount::CountersPaid),
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
