// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronatog {1}{U}
//! Creature — Atog, 1/2
//!
//! {0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once
//! each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::Chronatog
    .abilities(&[Ability::activated(Cost::mana(mana("{0}")))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(3, 3)], Duration::EndOfTurn),
            Effect::Keyword(&SKIP_TURN),
        ]))
        .once_each_turn()])
    .card();
