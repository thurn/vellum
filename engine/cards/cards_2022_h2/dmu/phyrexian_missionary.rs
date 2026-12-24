// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Missionary {1}{W}
//! Creature — Phyrexian Human Cleric, 2/3
//!
//! Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
//! Lifelink
//! When this creature enters, if it was kicked, return target creature card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread 0b2075078118, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianMissionary
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
