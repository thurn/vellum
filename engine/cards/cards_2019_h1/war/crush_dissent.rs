// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush Dissent {3}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you
//! don't control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread 657b6869f9de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushDissent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{2}")),
            amass(crate::tokens::ZOMBIES, 2),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
