// Generated from the card store by `just card header`: notes go below the end marker.
//! Frodo Baggins {G}{W}
//! Legendary Creature — Halfling Scout, 1/3
//!
//! Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you.
//! As long as Frodo Baggins is your Ring-bearer, it must be blocked if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

static MUST_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBeBlocked(Objects::This),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::FrodoBaggins
    .abilities(&[
        Ability::triggered(&ENTERS).effect(&ring_tempts(you())),
        Ability::rule_change(&MUST_BE_BLOCKED).only_if(&Condition::Is(
            Objects::This,
            Filter::RingBearer(&Players::You),
        )),
    ])
    .card()
    .creating(&crate::designations::RING_LEVELS);
