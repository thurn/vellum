// Generated from the card store by `just card header`: notes go below the end marker.
//! Excalbian Gamemaster {5}{W}
//! Creature — Excalbian, 6/6
//!
//! Strange new worlds — When this creature enters, create X 1/1 red Officer creature tokens, where
//! X is the number of differently named lands you control.
//! Whenever this creature or another creature you control dies, put a +1/+1 counter on target
//! creature you control.
// End of the generated card header.
// Provisional (unread c48f92b828e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Excalbian Gamemaster
static OFFICER: CardDef = Token::OfficerToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ExcalbianGamemaster
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &OFFICER,
                Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Arrival::NONE,
            )),
        Ability::triggered(&TRIGGER_1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card()
    .creating(&[&OFFICER]);
