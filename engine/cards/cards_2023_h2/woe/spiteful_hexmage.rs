// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Hexmage {B}
//! Creature — Human Warlock, 3/2
//!
//! When this creature enters, create a Cursed Role token attached to target creature you control.
//! (If you control another Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
// End of the generated card header.
// Provisional (unread 34994e9e7c9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CURSED_ROLE, create_role};

pub static CARD: CardDef = Printed::SpitefulHexmage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::Keyword(&create_role(&CURSED_ROLE, target())))])
    .card()
    .creating(&[&CURSED_ROLE]);
