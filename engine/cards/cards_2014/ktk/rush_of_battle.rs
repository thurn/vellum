// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Battle {3}{W}
//! Sorcery
//!
//! Creatures you control get +2/+1 until end of turn. Warrior creatures you control gain lifelink
//! until end of turn. (Damage dealt by those Warriors also causes their controller to gain that
//! much life.)
// End of the generated card header.
// Provisional (unread b8d7a3914eee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushOfBattle
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Warrior),
            ])),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
