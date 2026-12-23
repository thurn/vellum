// Generated from the card store by `just card header`: notes go below the end marker.
//! Faller's Faithful {2}{B}
//! Creature — Human Wizard, 3/1
//!
//! When this creature enters, destroy up to one other target creature. If that creature wasn't
//! dealt damage this turn, its controller draws two cards.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallersFaithful
    .abilities(&[when_enters(&sequence(&[
        destroy(target()),
        if_then(
            Condition::Not(&Condition::Is(target(), Filter::DealtDamageThisTurn)),
            &draw(controller_of(target()), 2),
        ),
    ]))
    .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())])
    .card();
