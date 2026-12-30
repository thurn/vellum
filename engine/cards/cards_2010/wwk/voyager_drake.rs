// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyager Drake {3}{U}
//! Creature — Drake, 3/3
//!
//! Multikicker {U} (You may pay an additional {U} any number of times as you cast this spell.)
//! Flying
//! When this creature enters, up to X target creatures gain flying until end of turn, where X is
//! the number of times this creature was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagerDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_amount(
            &Amount::Paid(PaidAmount::TimesKicked),
            TargetKind::Permanent,
            creature(),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Multikicker(mana("{U}"))])
    .card();
