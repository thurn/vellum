// Generated from the card store by `just card header`: notes go below the end marker.
//! Foot Elite {2}{W/B}
//! Creature — Human Ninja, 2/4
//!
//! Whenever this creature attacks, another target creature you control gets +1/+0 and gains
//! indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 713f626ec425, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootElite
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
