// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Shield {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+2 and has hexproof and "Whenever a creature with deathtouch blocks or
//! becomes blocked by this creature, destroy that creature."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::HEXPROOF),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::blocks_or_becomes_blocked_by(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::DEATHTOUCH),
        ])))
        .effect(&destroy(Objects::TriggeredOn)),
    ])
    .card();
