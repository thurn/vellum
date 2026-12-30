// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucille {1}{B}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has menace.
//! Whenever equipped creature attacks, defending player sacrifices a creature of their choice. If
//! they do, you create a Walker token.
//! Equip {4}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static WALKER: CardDef = Token::Walker.card();

static EQUIPPED_ATTACKS: Trigger =
    Trigger::of(vellum_card::TriggerEvent::Attacks, Subject::AttachedTo);

pub static CARD: CardDef = Printed::Lucille
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&EQUIPPED_ATTACKS).effect(&sequence(&[
            sacrifice_chosen(Players::DefendingPlayer, Filter::Types(Types::CREATURE), 1),
            if_then(Condition::Did, &create_tokens(you(), &WALKER, 1)),
        ])),
        Ability::equip(mana("{4}")),
    ])
    .card()
    .creating(&[&WALKER]);
