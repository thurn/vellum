// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhume {1}{B}
//! Sorcery
//!
//! Each player puts a creature card from their graveyard onto the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exhume
    .abilities(&[Ability::spell().effect(&sequence(&[
        collect_each(
            each_player(),
            &cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()),
            Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
        ),
        Effect::OwnersPut(&return_to_battlefield(those())),
    ]))])
    .card();
