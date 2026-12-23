// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Rabbit {2}{W}
//! Creature — Rabbit Soldier, 3/2
//!
//! Offspring {1} (You may pay an additional {1} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! When this creature enters, target creature you control gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidRabbit
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .casting(&[CastingOption::Offspring(mana("{1}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
