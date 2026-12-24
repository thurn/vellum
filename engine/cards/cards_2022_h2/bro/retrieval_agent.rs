// Generated from the card store by `just card header`: notes go below the end marker.
//! Retrieval Agent {3}{U}
//! Creature — Human Soldier, 2/5
//!
//! {2}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 7aa2afe7dc7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetrievalAgent
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
