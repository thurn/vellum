// Generated from the card store by `just card header`: notes go below the end marker.
//! Boss's Chauffeur {4}{W}
//! Creature — Elf Citizen, 0/0
//!
//! This creature enters with a number of +1/+1 counters on it equal to one plus the number of other
//! creatures you control.
//! Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
//! When this creature dies, create a 1/1 green and white Citizen creature token for each +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Boss's Chauffeur
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::BosssChauffeur
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Plus(
                1,
                &Amount::Count(&Objects::Other(&permanents(creature_you_control()))),
            ),
        )),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &CITIZEN,
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Alliance")])
    .card()
    .creating(&[&CITIZEN]);
