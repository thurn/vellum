// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemba's Banner {3}{W}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+1 for each creature you control.
//! Equip {2}{W}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

/// "For each creature you control".
static YOUR_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[creature(), yours()])));

pub static CARD: CardDef = Printed::KembasBanner
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &YOUR_CREATURES,
                &YOUR_CREATURES,
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{2}{W}")),
    ])
    .card()
    .creating(&[&REBEL]);
