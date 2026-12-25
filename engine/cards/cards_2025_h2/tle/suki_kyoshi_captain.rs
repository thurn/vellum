// Generated from the card store by `just card header`: notes go below the end marker.
//! Suki, Kyoshi Captain {2}{W}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! Other Warriors you control get +1/+1.
//! {3}{W}: Attacking Warriors you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (unread 53728c996b20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SukiKyoshiCaptain
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Warrior),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Subtype(Subtype::Warrior),
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
