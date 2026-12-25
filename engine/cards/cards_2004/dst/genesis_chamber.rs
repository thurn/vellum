// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Chamber {2}
//! Artifact
//!
//! Whenever a nontoken creature enters, if this artifact is untapped, that creature's controller
//! creates a 1/1 colorless Myr artifact creature token.
// End of the generated card header.
// Provisional (unread fb5ea4371973, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Genesis Chamber
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::GenesisChamber
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))
        .effect(&create_tokens(controller_of(that_card()), &MYR, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&MYR]);
