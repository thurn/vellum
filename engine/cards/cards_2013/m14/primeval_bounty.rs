// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Bounty {5}{G}
//! Enchantment
//!
//! Whenever you cast a creature spell, create a 3/3 green Beast creature token.
//! Whenever you cast a noncreature spell, put three +1/+1 counters on target creature you control.
//! Landfall — Whenever a land you control enters, you gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static BEAST: CardDef = Token::BeastToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PrimevalBounty
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&create_tokens(you(), &BEAST, 1)),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3)),
        Ability::triggered(&TRIGGER_1)
            .landfall()
            .effect(&gain_life(you(), 3)),
    ])
    .card()
    .creating(&[&BEAST]);
