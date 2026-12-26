// Generated from the card store by `just card header`: notes go below the end marker.
//! Nefarox, Overlord of Grixis {4}{B}{B}
//! Legendary Creature — Demon, 5/5
//!
//! Flying
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Whenever Nefarox attacks alone, defending player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 9e2c8b859465, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NefaroxOverlordOfGrixis
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::exalted(),
        Ability::triggered(
            &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
        )
        .effect(&sacrifice_chosen(
            defending_player(),
            Filter::Types(Types::CREATURE),
            1,
        )),
    ])
    .card();
