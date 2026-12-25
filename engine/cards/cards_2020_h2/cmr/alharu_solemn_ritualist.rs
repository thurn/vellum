// Generated from the card store by `just card header`: notes go below the end marker.
//! Alharu, Solemn Ritualist {4}{W}
//! Legendary Creature — Human Monk, 3/3
//!
//! When Alharu enters, put a +1/+1 counter on each of up to two other target creatures.
//! Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white
//! Spirit creature token with flying.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread e8a12dc53177, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alharu, Solemn Ritualist
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AlharuSolemnRitualist
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&SPIRIT]);
