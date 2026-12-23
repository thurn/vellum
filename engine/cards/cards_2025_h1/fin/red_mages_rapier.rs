// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Mage's Rapier {1}{R}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature has "Whenever you cast a noncreature spell, this creature gets +2/+0 until end
//! of turn" and is a Wizard in addition to its other types.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::RedMagesRapier
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Wizard),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&HERO]);
