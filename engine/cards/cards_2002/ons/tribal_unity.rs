// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribal Unity {X}{2}{G}
//! Instant
//!
//! Creatures of the creature type of your choice get +X/+X until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TribalUnity
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
