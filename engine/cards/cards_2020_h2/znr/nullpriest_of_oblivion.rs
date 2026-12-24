// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullpriest of Oblivion {1}{B}
//! Creature — Vampire Cleric, 2/1
//!
//! Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
//! Lifelink
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, if it was kicked, return target creature card from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullpriestOfOblivion
    .keywords(Keywords::LIFELINK.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
