// Generated from the card store by `just card header`: notes go below the end marker.
//! Night {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn.
//!
//! Day {2}{W}
//! Instant
//!
//! Creatures target player controls get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c2212d6a96a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::NightDay,
    PrintedShape::Night,
    &[
        Printed::Night.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Day.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&modify(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ))]),
    ],
);
