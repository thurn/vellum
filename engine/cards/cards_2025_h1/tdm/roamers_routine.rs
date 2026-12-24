// Generated from the card store by `just card header`: notes go below the end marker.
//! Roamer's Routine {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Harmonize {4}{G} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoamersRoutine
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .casting(&[CastingOption::harmonize(mana("{4}{G}"))])
    .card();
