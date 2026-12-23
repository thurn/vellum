// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthbender Ascension {2}{G}
//! Enchantment
//!
//! When this enchantment enters, earthbend 2. Then search your library for a basic land card, put
//! it onto the battlefield tapped, then shuffle.
//! Landfall — Whenever a land you control enters, put a quest counter on this enchantment. When you
//! do, if it has four or more quest counters on it, put a +1/+1 counter on target creature you
//! control. It gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_QUEST_COUNTERS: Condition = Condition::Compare(
    Amount::Counters(this(), CounterKind::Quest),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::EarthbenderAscension
    .abilities(&[
        when_enters(&sequence(&[
            earthbend(target(), Amount::Fixed(2)),
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ]))
        .target(&earthbend_target()),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::LAND), yours()])),
        ))
        .landfall()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 1),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .only_if(&FOUR_QUEST_COUNTERS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
