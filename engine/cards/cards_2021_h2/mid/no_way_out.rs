// Generated from the card store by `just card header`: notes go below the end marker.
//! No Way Out {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards. You create a 2/2 black Zombie creature token with decayed.
//! (It can't block. When it attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (unread 2acdfbdece5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::NoWayOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 2),
            create_tokens(you(), &ZOMBIE_DECAYED, 1),
        ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
