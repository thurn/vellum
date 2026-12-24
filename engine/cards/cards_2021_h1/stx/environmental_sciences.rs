// Generated from the card store by `just card header`: notes go below the end marker.
//! Environmental Sciences {2}
//! Sorcery — Lesson
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You
//! gain 2 life.
// End of the generated card header.
// Provisional (unread ddc1f31f91b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnvironmentalSciences
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
        gain_life(you(), 2),
    ]))])
    .card();
