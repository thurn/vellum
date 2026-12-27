// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Return {2}{B}
//! Instant
//!
//! Choose target creature card in a graveyard that was put there from the battlefield this turn.
//! Put that card onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimReturn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ])))
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            target(),
            you(),
        )))])
    .card();
