// Generated from the card store by `just card header`: notes go below the end marker.
//! Zulaport Duelist {U}
//! Creature — Human Rogue, 1/1
//!
//! Flash
//! When this creature enters, up to one target creature gets -2/-0 until end of turn. Its
//! controller mills two cards. (They put the top two cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 46b3daa008ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZulaportDuelist
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
            mill(controller_of(target()), 2),
        ]))])
    .card();
