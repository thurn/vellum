// Generated from the card store by `just card header`: notes go below the end marker.
//! Replication Specialist {4}{U}
//! Creature — Moonfolk Artificer, 3/4
//!
//! Flying
//! Whenever a nontoken artifact you control enters, you may pay {1}{U}. If you do, create a token
//! that's a copy of that artifact.
// End of the generated card header.
// Provisional (unread 11e5dae1bd55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ReplicationSpecialist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}{U}")),
        if_then(if_you_do(), &create_copy(you(), that_card())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Artifact))])])
    .card();
