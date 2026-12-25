// Generated from the card store by `just card header`: notes go below the end marker.
//! Forerunner of the Empire {3}{R}
//! Creature — Human Soldier, 1/3
//!
//! When this creature enters, you may search your library for a Dinosaur card, reveal it, then
//! shuffle and put that card on top.
//! Whenever a Dinosaur you control enters, you may have this creature deal 1 damage to each
//! creature.
// End of the generated card header.
// Provisional (unread ed5089895db8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dinosaur),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ForerunnerOfTheEmpire
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Dinosaur),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::triggered(&TRIGGER_0).effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            },
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
