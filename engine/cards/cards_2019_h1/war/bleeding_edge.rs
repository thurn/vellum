// Generated from the card store by `just card header`: notes go below the end marker.
//! Bleeding Edge {1}{B}{B}
//! Sorcery
//!
//! Up to one target creature gets -2/-2 until end of turn. Amass Zombies 2. (Put two +1/+1 counters
//! on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black
//! Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread 8362ef604691, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BleedingEdge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            amass(crate::tokens::ZOMBIES, 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
