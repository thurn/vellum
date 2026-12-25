// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Errant {3}{R}
//! Creature — Ogre Knight, 3/4
//!
//! Whenever this creature attacks, another target attacking Knight gains menace until end of turn.
//! (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 2aee56047f14, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreErrant
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Knight), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))])
    .card();
