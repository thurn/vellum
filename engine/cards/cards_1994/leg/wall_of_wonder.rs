// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Wonder {2}{U}{U}
//! Creature — Wall, 1/5
//!
//! Defender (This creature can't attack.)
//! {2}{U}{U}: This creature gets +4/-4 until end of turn and can attack this turn as though it
//! didn't have defender.
// End of the generated card header.
// Provisional (unread 39175b3d9359, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfWonder
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ModifyPt(4, -4)],
                Duration::EndOfTurn,
            ),
            Effect::ChangeRule {
                rule: &attack_despite_defender(Objects::This),
                duration: Duration::EndOfTurn,
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared])
        .refers(&[(1, Reference::It)])])
    .card();
