// Generated from the card store by `just card header`: notes go below the end marker.
//! Onward {2}{R}
//! Instant
//!
//! Target creature gets +X/+0 until end of turn, where X is its power.
//!
//! Victory {2}{W}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Target creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OnwardVictory,
    PrintedShape::Onward,
    &[
        Printed::Onward.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(target()),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Victory
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
