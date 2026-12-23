// Generated from the card store by `just card header`: notes go below the end marker.
//! White Mage's Staff {1}{W}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+1, has "Whenever this creature attacks, you gain 1 life," and is a
//! Cleric in addition to its other types.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::WhiteMagesStaff
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Cleric),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[whenever_attacks(&gain_life(you(), 1))])
    .card()
    .creating(&[&HERO]);
