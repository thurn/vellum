// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedpod Squire {3}{W/U}
//! Creature — Bird Scout, 3/3
//!
//! Flying
//! Whenever this creature attacks, target creature you control without flying gets +1/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 0ea3e0a3ba93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedpodSquire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
