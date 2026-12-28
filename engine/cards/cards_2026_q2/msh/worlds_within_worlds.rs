// Generated from the card store by `just card header`: notes go below the end marker.
//! Worlds Within Worlds {5}{G}{U}
//! Sorcery
//!
//! Exile all creatures. Each player may put any number of creature cards from their hand onto the
//! battlefield. Then put all cards exiled this way into their owners' hands. Exile Worlds Within
//! Worlds.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldsWithinWorlds
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(creature())),
        for_each_player(
            each_player(),
            &may_choose_hidden(
                that_player(),
                cards_in(Zone::Hand, &that_player(), creature()),
                Prompt::new(Purpose::Choose)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
        return_to_hand(Objects::ExiledThisWay),
        exile(this()),
    ]))])
    .card();
