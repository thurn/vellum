// Generated from the card store by `just card header`: notes go below the end marker.
//! Recruitment Drive {2}{W}
//! Sorcery
//!
//! Roll a d20.
//! 1—9 | Create two 1/1 white Soldier creature tokens.
//! 10—19 | Create two 2/2 white Knight creature tokens.
//! 20 | Create three 2/2 white Knight creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();
static KNIGHT: CardDef = Token::KnightToken.card();

pub static CARD: CardDef = Printed::RecruitmentDrive
    .abilities(&[Ability::spell().effect(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[create_tokens(you(), &SOLDIER, 2)]),
            row(10, 19, &[create_tokens(you(), &KNIGHT, 2)]),
            row(20, 20, &[create_tokens(you(), &KNIGHT, 3)]),
        ],
    ))])
    .card()
    .creating(&[&SOLDIER, &KNIGHT]);
