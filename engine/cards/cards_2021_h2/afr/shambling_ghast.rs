// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Ghast {B}
//! Creature — Zombie, 1/1
//!
//! When this creature dies, choose one —
//! • Target creature an opponent controls gets -1/-1 until end of turn.
//! • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Provisional (unread ac9833affec9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ShamblingGhast
    .abilities(&[
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            ),
            Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
