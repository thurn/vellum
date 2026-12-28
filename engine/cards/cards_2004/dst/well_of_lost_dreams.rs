// Generated from the card store by `just card header`: notes go below the end marker.
//! Well of Lost Dreams {4}
//! Artifact
//!
//! Whenever you gain life, you may pay {X}, where X is less than or equal to the amount of life you
//! gained. If you do, draw X cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::WellOfLostDreams
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            may_pay_x_at_most(you(), mana("{X}"), &Amount::Carried),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ])),
    ])
    .card();
