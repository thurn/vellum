// Generated from the card store by `just card header`: notes go below the end marker.
//! Crippling Fear {2}{B}{B}
//! Sorcery
//!
//! Choose a creature type. Creatures that aren't of the chosen type get -3/-3 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CripplingFear
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Chosen(ChosenKind::CreatureType)),
            ])),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
