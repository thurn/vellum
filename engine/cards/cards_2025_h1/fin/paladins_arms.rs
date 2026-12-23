// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin's Arms {2}{W}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+1, has ward {1}, and is a Knight in addition to its other types.
//! Lightbringer and Hero's Shield — Equip {4} ({4}: Attach to target creature you control. Equip
//! only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::PaladinsArms
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Knight),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .flavor_words(&[FlavorWord::new(2, "Lightbringer and Hero's Shield")])
    .card()
    .creating(&[&HERO]);
