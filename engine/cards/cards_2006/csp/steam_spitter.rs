// Generated from the card store by `just card header`: notes go below the end marker.
//! Steam Spitter {4}{G}
//! Creature — Spider, 1/5
//!
//! Reach (This creature can block creatures with flying.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 8816f19929c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteamSpitter
    .keywords(Keywords::REACH)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
