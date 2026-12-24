// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistmeadow Witch {1}{W/U}
//! Creature — Kithkin Wizard, 1/1
//!
//! {2}{W}{U}: Exile target creature. Return that card to the battlefield under its owner's control
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread e361d1ad7354, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistmeadowWitch
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}{U}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
