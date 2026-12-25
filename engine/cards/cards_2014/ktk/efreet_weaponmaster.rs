// Generated from the card store by `just card header`: notes go below the end marker.
//! Efreet Weaponmaster {3}{U}{R}{W}
//! Creature — Efreet Monk, 4/3
//!
//! First strike
//! When this creature enters or is turned face up, another target creature you control gets +3/+0
//! until end of turn.
//! Morph {2}{U}{R}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (unread 806d498bbfd5, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = modify(
    target(),
    &[Modification::ModifyPt(3, 0)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::EfreetWeaponmaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}{R}{W}")))])
    .card();
