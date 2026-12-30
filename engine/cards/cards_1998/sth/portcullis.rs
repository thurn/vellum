// Generated from the card store by `just card header`: notes go below the end marker.
//! Portcullis {4}
//! Artifact
//!
//! Whenever a creature enters, if there are two or more other creatures on the battlefield, exile
//! that creature. Return that card to the battlefield under its owner's control when this artifact
//! leaves the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
);

/// "There are two or more other creatures on the battlefield": other than the one that entered.
const TWO_OTHERS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::Portcullis
    .abilities(&[
        Ability::triggered(&CREATURE_ENTERS)
            .only_if(&TWO_OTHERS)
            .effect(&sequence(&[
                exile(Objects::TriggeredOn),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::LEAVES.next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
