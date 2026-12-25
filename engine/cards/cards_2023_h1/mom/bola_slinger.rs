// Generated from the card store by `just card header`: notes go below the end marker.
//! Bola Slinger {3}{W}
//! Creature — Cat Soldier, 2/2
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Whenever this creature attacks, tap target artifact or creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED: Ability = Ability::triggered(&Trigger::ATTACKS)
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ]),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ]),
    ))
    .effect(&Effect::Tap(target()));

pub static CARD: CardDef = Printed::BolaSlinger
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .card();
