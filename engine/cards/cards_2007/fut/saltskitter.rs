// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltskitter {3}{W}
//! Creature — Wurm, 3/4
//!
//! Whenever another creature enters, exile this creature. Return this creature to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread e34d8371edbd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Saltskitter
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&sequence(&[exile(this()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
