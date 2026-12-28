// Generated from the card store by `just card header`: notes go below the end marker.
//! Anurid Brushhopper {1}{G}{W}
//! Creature — Frog Beast, 3/4
//!
//! Discard two cards: Exile this creature. Return it to the battlefield under its owner's control
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnuridBrushhopper
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .effect(&sequence(&[exile(this()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
