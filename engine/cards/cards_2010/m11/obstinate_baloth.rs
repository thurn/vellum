// Generated from the card store by `just card header`: notes go below the end marker.
//! Obstinate Baloth {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! When this creature enters, you gain 4 life.
//! If a spell or ability an opponent controls causes you to discard this card, put it onto the
//! battlefield instead of putting it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObstinateBaloth
    .abilities(&[
        when_enters(&gain_life(you(), 4)),
        Ability::discarded_onto_battlefield(),
    ])
    .card();
