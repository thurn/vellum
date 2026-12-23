// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain's Claws {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Whenever equipped creature attacks, create a 1/1 white Kor Ally creature token that's tapped and
//! attacking.
//! Equip {1}
// End of the generated card header.
// Phase draft 29fedc06e892: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Captain's Claws
static KOR_ALLY: CardDef = Token::KorAllyToken.card();

pub static CARD: CardDef = Printed::CaptainsClaws
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_attacking_tokens(
            you(),
            &KOR_ALLY,
            1,
            each_opponent(),
        )),
        Ability::equip(mana("{1}")),
    ])
    .card()
    .creating(&[&KOR_ALLY]);
