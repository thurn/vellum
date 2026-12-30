// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeweled Torque {2}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! Whenever a player casts a spell of the chosen color, you may pay {2}. If you do, you gain 2
//! life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeweledTorque
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::casts(
            each_player(),
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::mana(mana("{2}"))),
            if_then(Condition::Did, &gain_life(you(), 2)),
        ])),
    ])
    .card();
