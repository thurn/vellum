// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshdrinker Giant {3}{G}{G}
//! Creature — Giant Warrior, 4/3
//!
//! When this creature enters, destroy target Island or Swamp an opponent controls.
// End of the generated card header.
// Provisional (unread 01f283b8a519, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshdrinkerGiant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
