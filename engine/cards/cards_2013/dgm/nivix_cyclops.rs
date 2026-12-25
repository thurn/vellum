// Generated from the card store by `just card header`: notes go below the end marker.
//! Nivix Cyclops {1}{U}{R}
//! Creature — Cyclops, 1/4
//!
//! Defender
//! Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn and
//! can attack this turn as though it didn't have defender.
// End of the generated card header.
// Provisional (unread 7b7fe19e22d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivixCyclops
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                modify(this(), &[Modification::ModifyPt(3, 0)], Duration::EndOfTurn),
                Effect::ChangeRule {
                    rule: &attack_despite_defender(Objects::This),
                    duration: Duration::EndOfTurn,
                },
            ],
        )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared])
        .refers(&[(1, Reference::It)])])
    .card();
