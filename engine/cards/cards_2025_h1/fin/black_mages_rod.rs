// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Mage's Rod {1}{B}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+0, has "Whenever you cast a noncreature spell, this creature deals 1
//! damage to each opponent," and is a Wizard in addition to its other types.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::BlackMagesRod
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Wizard),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card()
    .creating(&[&HERO]);
