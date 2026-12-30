// Generated from the card store by `just card header`: notes go below the end marker.
//! Charismatic Conqueror {1}{W}
//! Creature — Vampire Soldier, 2/2
//!
//! Vigilance
//! Whenever an artifact or creature an opponent controls enters untapped, they may tap that
//! permanent. If they don't, you create a 1/1 white Vampire creature token with lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Charismatic Conqueror
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

/// "An artifact or creature an opponent controls enters untapped".
const ENTERS_UNTAPPED: Trigger = Trigger::of(
    TriggerEvent::EntersUntapped,
    vellum_card::Subject::A(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::CharismaticConqueror
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&ENTERS_UNTAPPED).effect(&sequence(&[
        may(
            controller_of(Objects::TriggeredOn),
            &Effect::Tap(that_card()),
        ),
        if_then(
            Condition::Not(&Condition::Did),
            &create_tokens(you(), &VAMPIRE, 1),
        ),
    ]))])
    .card()
    .creating(&[&VAMPIRE]);
