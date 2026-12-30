// Generated from the card store by `just card header`: notes go below the end marker.
//! Reprocess {2}{B}{B}
//! Sorcery
//!
//! Sacrifice any number of artifacts, creatures, and/or lands. Draw a card for each permanent
//! sacrificed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reprocess
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
                yours(),
            ])),
            Prompt::new(Purpose::Sacrifice),
        ),
        sacrifice(those()),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))])
    .card();
