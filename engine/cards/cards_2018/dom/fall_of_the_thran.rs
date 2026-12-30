// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the Thran {5}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy all lands.
//! II, III — Each player returns two land cards from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURN_LANDS: Effect = sequence(&[
    for_each_player(
        each_player(),
        &Effect::ChooseCards {
            player: that_player(),
            among: cards_in(Zone::Graveyard, &that_player(), Filter::Types(Types::LAND)),
            count: Amount::Fixed(2),
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
        },
    ),
    Effect::OwnersPut(&return_to_battlefield(those())),
]);

pub static CARD: CardDef = Printed::FallOfTheThran
    .abilities(&[
        Ability::chapter(1).effect(&destroy(permanents(Filter::Types(Types::LAND)))),
        Ability::chapters::<2, 3>().effect(&RETURN_LANDS),
    ])
    .card();
