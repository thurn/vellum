// Generated from the card store by `just card header`: notes go below the end marker.
//! Webspinner Cuff {2}{G}
//! Artifact Creature — Equipment Spider, 1/4
//!
//! Reach
//! Equipped creature gets +1/+4 and has reach.
//! Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (unread 35e3a5f75e05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WebspinnerCuff
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 4),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::reconfigure_attach(mana("{4}")),
        Ability::reconfigure_unattach(mana("{4}")),
    ])
    .card();
