// Generated from the card store by `just card header`: notes go below the end marker.
//! Subjugate the Hobbits {5}{U}{U}
//! Sorcery
//!
//! Gain control of each noncommander creature with mana value 3 or less.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubjugateTheHobbits
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Commander),
            mana_value_at_most(3),
        ])),
        &[Modification::Control],
        Duration::Indefinite,
    ))])
    .card();
