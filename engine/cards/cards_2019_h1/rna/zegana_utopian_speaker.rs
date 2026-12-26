// Generated from the card store by `just card header`: notes go below the end marker.
//! Zegana, Utopian Speaker {2}{G}{U}
//! Legendary Creature — Merfolk Wizard, 4/4
//!
//! When Zegana enters, if you control another creature with a +1/+1 counter on it, draw a card.
//! {4}{G}{U}: Adapt 4. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on
//! it.)
//! Each creature you control with a +1/+1 counter on it has trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZeganaUtopianSpeaker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        with_counter(CounterKind::PlusOne),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{4}{G}{U}"))).effect(&Effect::Adapt(4)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
