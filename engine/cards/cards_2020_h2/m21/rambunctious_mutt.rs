// Generated from the card store by `just card header`: notes go below the end marker.
//! Rambunctious Mutt {3}{W}{W}
//! Creature — Dog, 3/4
//!
//! When this creature enters, destroy target artifact or enchantment an opponent controls.
// End of the generated card header.
// Provisional (unread cef0746bc8ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RambunctiousMutt
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
