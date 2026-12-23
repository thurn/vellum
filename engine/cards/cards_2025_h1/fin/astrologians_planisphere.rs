// Generated from the card store by `just card header`: notes go below the end marker.
//! Astrologian's Planisphere {1}{U}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature is a Wizard in addition to its other types and has "Whenever you cast a
//! noncreature spell and whenever you draw your third card each turn, put a +1/+1 counter on this
//! creature."
//! Diana — Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

const THIRD_DRAW: Trigger = Trigger::draws_nth(Players::You, 3);
const CAST_OR_THIRD_DRAW: Trigger = Trigger::casts(Players::You, noncreature()).also(&THIRD_DRAW);

pub static CARD: CardDef = Printed::AstrologiansPlanisphere
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Wizard),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&CAST_OR_THIRD_DRAW).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Diana")])
    .card()
    .creating(&[&HERO]);
