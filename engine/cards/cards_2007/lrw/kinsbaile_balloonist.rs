// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Balloonist {3}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! Flying
//! Whenever this creature attacks, you may have target creature gain flying until end of turn.
// End of the generated card header.
// Provisional (unread 613afe967d8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinsbaileBalloonist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
