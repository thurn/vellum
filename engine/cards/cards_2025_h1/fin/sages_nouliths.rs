// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Nouliths {1}{U}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+0, has "Whenever this creature attacks, untap target attacking
//! creature," and is a Cleric in addition to its other types.
//! Hagneia — Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::SagesNouliths
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Cleric),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::Untap(target()))])
    .flavor_words(&[FlavorWord::new(2, "Hagneia")])
    .card()
    .creating(&[&HERO]);
