// Generated from the card store by `just card header`: notes go below the end marker.
//! Startle {1}{U}
//! Instant
//!
//! Target creature gets -2/-0 until end of turn. Create a 2/2 black Zombie creature token with
//! decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 5fd522b3d1f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::Startle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &ZOMBIE_DECAYED, 1),
            draw(you(), 1),
        ]))])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
