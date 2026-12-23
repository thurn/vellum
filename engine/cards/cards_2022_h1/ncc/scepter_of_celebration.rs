// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Celebration {2}{G}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has trample.
//! Whenever equipped creature deals combat damage to a player, create that many 1/1 green and white
//! Citizen creature tokens.
//! Equip {3}
// End of the generated card header.
// Phase draft cc2a15d335fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Scepter of Celebration
use vellum_card::{Dealing, DealtTo, Subject};
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::ScepterOfCelebration
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&create_tokens_arriving(
            you(),
            &CITIZEN,
            Amount::Carried,
            Arrival::NONE,
        )),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&CITIZEN]);
