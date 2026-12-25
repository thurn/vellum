// Generated from the card store by `just card header`: notes go below the end marker.
//! Beamtown Beatstick {R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Whenever equipped creature deals combat damage to a player or battle, create a Treasure token.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BeamtownBeatstick
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::PlayerOrBattle,
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&TREASURE]);
