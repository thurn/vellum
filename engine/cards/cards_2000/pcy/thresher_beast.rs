// Generated from the card store by `just card header`: notes go below the end marker.
//! Thresher Beast {3}{G}{G}
//! Creature — Beast, 4/4
//!
//! Whenever this creature becomes blocked, defending player sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread 10297ecf4bd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThresherBeast
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&sacrifice_chosen(
            defending_player(),
            Filter::Types(Types::LAND),
            1,
        )),
    ])
    .card();
