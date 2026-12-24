// Generated from the card store by `just card header`: notes go below the end marker.
//! Malfunctioning Holodeck {2}{W}
//! Artifact
//!
//! Ward {2} (Whenever this artifact becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this artifact enters, exile target nonland permanent an opponent controls until this
//! artifact leaves the battlefield.
// End of the generated card header.
// Provisional (unread 9fa33eda43ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalfunctioningHolodeck
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
