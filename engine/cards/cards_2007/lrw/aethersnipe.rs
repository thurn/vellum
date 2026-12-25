// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethersnipe {5}{U}
//! Creature — Elemental, 4/4
//!
//! When this creature enters, return target nonland permanent to its owner's hand.
//! Evoke {1}{U}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread f53da571081d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aethersnipe
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{U}{U}"),
        parts: &[],
    }])
    .card();
