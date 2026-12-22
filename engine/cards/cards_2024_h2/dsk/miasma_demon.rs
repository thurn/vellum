// Generated from the card store by `just card header`: notes go below the end marker.
//! Miasma Demon {4}{B}{B}
//! Creature — Demon, 5/4
//!
//! Flying
//! When this creature enters, you may discard any number of cards. When you do, up to that many
//! target creatures each get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiasmaDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            discard_up_to(you(), u8::MAX),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature(),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
