// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Leadership {1}{R/W}
//! Instant
//!
//! Until end of turn, double target creature's power and it gains first strike.
//!
//! Legion Stronghold
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LegionLeadership,
    PrintedShape::LegionLeadership,
    &[
        Printed::LegionLeadership.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::MultiplyPt {
                        factor: 2,
                        power: true,
                        toughness: false,
                    },
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ))]),
        Printed::LegionStronghold.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b00_1001,
                amount: 1,
            }),
        ]),
    ],
);
