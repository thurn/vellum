// Generated from the card store by `just card header`: notes go below the end marker.
//! Nefashu {4}{B}{B}
//! Creature — Zombie Mutant, 5/3
//!
//! Whenever this creature attacks, up to five target creatures each get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 3657d67f9d90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nefashu
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to(
            5,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
