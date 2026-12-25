// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo, the Balance {3}{W}
//! Legendary Creature — Mutant Ninja Turtle, 3/3
//!
//! Whenever a token you control enters, you may put a +1/+1 counter on each creature you control.
//! Do this only once each turn.
//! {W}{U}{B}{R}{G}: Creatures you control gain menace, trample, and lifelink until end of turn.
//! Partner—Character select (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (unread 90c228a3c7f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
);

pub static CARD: CardDef = Printed::LeonardoTheBalance
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .do_only_once_each_turn()
            .effect(&may(
                you(),
                &add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            )),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::MENACE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select")),
    ])
    .card();
