// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Lust {1}{R}
//! Instant
//!
//! If target creature has toughness 5 or greater, it gets +4/-4 until end of turn. Otherwise, it
//! gets +4/-X until end of turn, where X is its toughness minus 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOUGHNESS_LESS_ONE: Amount =
    Amount::Difference(&Amount::Toughness(target()), &Amount::Fixed(1));

pub static CARD: CardDef = Printed::BloodLust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Toughness(target()),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(4, -4)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[
                    Modification::ModifyPt(4, 0),
                    Modification::minus_pt_by(&Amount::Fixed(0), &TOUGHNESS_LESS_ONE),
                ],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
