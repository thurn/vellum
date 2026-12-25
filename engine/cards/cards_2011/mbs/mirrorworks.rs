// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorworks {5}
//! Artifact
//!
//! Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a
//! token that's a copy of that artifact.
// End of the generated card header.
// Provisional (unread 8e4e33bba724, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Mirrorworks
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(if_you_do(), &create_copy(you(), that_card())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Artifact))])])
    .card();
