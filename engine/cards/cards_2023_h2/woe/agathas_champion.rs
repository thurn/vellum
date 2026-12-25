// Generated from the card store by `just card header`: notes go below the end marker.
//! Agatha's Champion {4}{G}
//! Creature — Human Knight, 4/4
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Trample
//! When this creature enters, if it was bargained, it fights up to one target creature you don't
//! control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgathasChampion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Bargain))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&yours())]),
        ))
        .effect(&fight(this(), target()))])
    .casting(&[CastingOption::Bargain])
    .card();
