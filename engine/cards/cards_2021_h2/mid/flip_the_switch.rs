// Generated from the card store by `just card header`: notes go below the end marker.
//! Flip the Switch {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {4}. Create a 2/2 black Zombie creature token
//! with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (unread e59a8dfc5bad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::FlipTheSwitch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{4}")),
            create_tokens(you(), &ZOMBIE_DECAYED, 1),
        ]))])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
