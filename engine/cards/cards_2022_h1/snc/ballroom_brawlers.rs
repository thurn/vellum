// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballroom Brawlers {3}{W}{W}
//! Creature — Human Warrior, 3/5
//!
//! Whenever this creature attacks, this creature and up to one other target creature you control
//! both gain your choice of first strike or lifelink until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallroomBrawlers
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()]))
                .optional()
                .other(),
        )
        .effect(&modify_by_choice(
            Objects::And(&this(), &target()),
            &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
