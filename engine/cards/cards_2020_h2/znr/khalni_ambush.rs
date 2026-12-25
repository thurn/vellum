// Generated from the card store by `just card header`: notes go below the end marker.
//! Khalni Ambush {2}{G}
//! Instant
//!
//! Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
//!
//! Khalni Territory
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 9801a55cb97c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KhalniAmbush,
    PrintedShape::KhalniAmbush,
    &[
        Printed::KhalniAmbush.abilities(&[Ability::spell()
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
            .effect(&fight(target(), nth_target(1)))]),
        Printed::KhalniTerritory.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
