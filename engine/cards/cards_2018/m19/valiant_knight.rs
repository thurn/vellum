// Generated from the card store by `just card header`: notes go below the end marker.
//! Valiant Knight {3}{W}
//! Creature — Human Knight, 3/4
//!
//! Other Knights you control get +1/+1.
//! {3}{W}{W}: Knights you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (unread 2797c19b5109, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValiantKnight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Knight),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Knight),
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
