// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightkeeper of Emeria {3}{W}
//! Creature — Angel, 2/4
//!
//! Multikicker {W} (You may pay an additional {W} any number of times as you cast this spell.)
//! Flying
//! When this creature enters, you gain 2 life for each time it was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightkeeperOfEmeria
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Paid(PaidAmount::TimesKicked)),
        }),
    ])
    .casting(&[CastingOption::Multikicker(mana("{W}"))])
    .card();
