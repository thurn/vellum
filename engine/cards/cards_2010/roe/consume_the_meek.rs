// Generated from the card store by `just card header`: notes go below the end marker.
//! Consume the Meek {3}{B}{B}
//! Instant
//!
//! Destroy each creature with mana value 3 or less. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumeTheMeek
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            mana_value_at_most(3),
        ])))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
