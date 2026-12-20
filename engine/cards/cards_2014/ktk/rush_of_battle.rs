// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Battle {3}{W}
//! Sorcery
//!
//! Creatures you control get +2/+1 until end of turn. Warrior creatures you control gain lifelink
//! until end of turn. (Damage dealt by those Warriors also causes their controller to gain that
//! much life.)
// End of the generated card header.
// Phase draft b8d7a3914eee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
