// Generated from the card store by `just card header`: notes go below the end marker.
//! Arden Angel {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! At the beginning of your upkeep, if Arden Angel is in your graveyard, roll a four-sided die. If
//! the result is 1, return Arden Angel from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArdenAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&Effect::roll_d(
                4,
                &[row(1, 1, &[return_to_battlefield(this())]), row(2, 4, &[])],
            )),
    ])
    .card();
