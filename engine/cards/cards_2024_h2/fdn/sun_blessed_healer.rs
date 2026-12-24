// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Blessed Healer {1}{W}
//! Creature — Human Cleric, 3/1
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature enters, if it was kicked, return target nonland permanent card with mana
//! value 2 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunBlessedHealer
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
