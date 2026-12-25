// Generated from the card store by `just card header`: notes go below the end marker.
//! Nether Void {3}{B}
//! World Enchantment
//!
//! Whenever a player casts a spell, counter it unless that player pays {3}.
// End of the generated card header.
// Provisional (unread 5ea88268b3be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetherVoid
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&unless_pays(
            &counter(Objects::TriggeredOn),
            that_player(),
            mana("{3}"),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
