// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka and Suki {U}{R}{W}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! Whenever Sokka and Suki or another Ally you control enters, attach up to one target Equipment
//! you control to that creature.
//! Whenever an Equipment you control enters, create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ])),
);
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::SokkaAndSuki
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]),
            ))
            .effect(&attach(target(), Objects::TriggeredOn)),
        Ability::triggered(&TRIGGER_1).effect(&create_tokens(you(), &ALLY, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&ALLY]);
