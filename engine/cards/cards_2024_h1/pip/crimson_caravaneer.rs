// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Caravaneer {2}{R}
//! Creature — Human Scout, 1/2
//!
//! Double strike, trample
//! Whenever this creature deals combat damage to a player, create a Junk token. (It's an artifact
//! with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this
//! turn. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 76bdf3d9522d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::CrimsonCaravaneer
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &JUNK,
            1,
        )),
    ])
    .card()
    .creating(&[&JUNK]);
