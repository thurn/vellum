// Generated from the card store by `just card header`: notes go below the end marker.
//! Hook Swords {2}{R/W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 white Ally creature token, then attach this Equipment
//! to it.
//! During your turn, equipped creature gets +1/+1 and has first strike.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 5acd8a4f69eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hook Swords
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::HookSwords
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ALLY, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ALLY]);
