// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Slayer {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature deals damage to a Vampire, destroy that creature.
// End of the generated card header.
// Provisional (unread 04e8ba38a44a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VampireSlayer
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&const { Filter::Subtype(Subtype::Vampire) }),
    ))
    .effect(&destroy(that_card()))])
    .card();
