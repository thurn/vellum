// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobile Fort {4}
//! Artifact Creature — Wall, 0/6
//!
//! Defender (This creature can't attack.)
//! {3}: This creature gets +3/-1 until end of turn and can attack this turn as though it didn't
//! have defender. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 728c0c44c732, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MobileFort
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .once_each_turn()
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::ModifyPt(3, -1)],
                Duration::EndOfTurn,
            ),
            Effect::ChangeRule {
                rule: &attack_despite_defender(Objects::This),
                duration: Duration::EndOfTurn,
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared])
        .refers(&[(1, Reference::It)])])
    .card();
