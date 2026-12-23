// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Knight's Greatsword {2}{B}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +3/+0 and is a Knight in addition to its other types.
//! Chaosbringer — Equip—Pay 3 life. Activate only once each turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::DarkKnightsGreatsword
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddSubtype(Subtype::Knight),
            ],
        }),
        Ability::equip_for(Cost::of_parts(&[CostPart::Life(3)])).once_each_turn(),
    ])
    .flavor_words(&[FlavorWord::new(2, "Chaosbringer")])
    .card()
    .creating(&[&HERO]);
