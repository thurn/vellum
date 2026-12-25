// Generated from the card store by `just card header`: notes go below the end marker.
//! Dinosaur Hunter {1}{B}
//! Creature — Human Pirate, 2/2
//!
//! Whenever this creature deals damage to a Dinosaur, destroy that creature.
// End of the generated card header.
// Provisional (unread f147e98e9a4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::DinosaurHunter
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&const { Filter::Subtype(Subtype::Dinosaur) }),
    ))
    .effect(&destroy(that_card()))])
    .card();
