// Generated from the card store by `just card header`: notes go below the end marker.
//! Defensive Maneuvers {3}{W}
//! Instant
//!
//! Creatures of the creature type of your choice get +0/+4 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefensiveManeuvers
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            &[Modification::ModifyPt(0, 4)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
