// Generated from the card store by `just card header`: notes go below the end marker.
//! The Great Henge {7}{G}{G}
//! Legendary Artifact
//!
//! This spell costs {X} less to cast, where X is the greatest power among creatures you control.
//! {T}: Add {G}{G}. You gain 2 life.
//! Whenever a nontoken creature you control enters, put a +1/+1 counter on it and draw a card.
// End of the generated card header.
// Provisional (unread b43074895d81, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheGreatHenge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::of(ManaColor::Green, 2)),
                gain_life(you(), 2),
            ]),
        ),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
