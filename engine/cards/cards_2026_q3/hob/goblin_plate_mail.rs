// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Plate Mail {1}{B/R}
//! Artifact — Equipment
//!
//! When this Equipment enters, amass Goblins 1, then attach this Equipment to the amassed Army. (To
//! amass Goblins 1, put a +1/+1 counter on an Army you control. It's also a Goblin. If you don't
//! control an Army, create a 0/0 black Goblin Army creature token first.)
//! Equipped creature gets +1/+0 and has menace.
//! Equip {4}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::{GOBLIN_ARMY, GOBLINS};

pub static CARD: CardDef = Printed::GoblinPlateMail
    .abilities(&[
        when_enters(&sequence(&[amass(GOBLINS, 1), attach(this(), those())])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card()
    .creating(&[&GOBLIN_ARMY]);
