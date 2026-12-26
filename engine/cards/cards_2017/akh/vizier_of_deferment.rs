// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of Deferment {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! Flash
//! When this creature enters, you may exile target creature if it attacked or blocked this turn.
//! Return that card to the battlefield under its owner's control at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfDeferment
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&if_then(
                Condition::Is(
                    target(),
                    Filter::AnyOf(&[Filter::AttackedThisTurn, Filter::BlockedThisTurn]),
                ),
                &may(you(), &sequence(&[exile(target()), delay_with(1, those())])),
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
