// Generated from the card store by `just card header`: notes go below the end marker.
//! Go for Blood {1}{R}
//! Sorcery
//!
//! Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 7d03d4352db2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoForBlood
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
        Ability::cycling(mana("{1}")),
    ])
    .card();
