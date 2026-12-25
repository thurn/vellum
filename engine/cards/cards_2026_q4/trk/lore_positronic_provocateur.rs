// Generated from the card store by `just card header`: notes go below the end marker.
//! Lore, Positronic Provocateur {1}{U/B}{U/B}
//! Legendary Artifact Creature — Android Rogue, 2/3
//!
//! When Lore enters, choose one —
//! • Target creature gets +1/+0 until end of turn and can't be blocked this turn.
//! • Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 58005d7c4234, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LorePositronicProvocateur
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    modify(
                        target(),
                        &[Modification::ModifyPt(1, 0)],
                        Duration::EndOfTurn,
                    ),
                    change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::BeBlocked(target()),
                            when: When::AsUsual,
                        },
                        Duration::EndOfTurn,
                    ),
                ]),
                &[TargetSpec::creature()],
            ),
            Mode::new(&surveil(you(), 2), &[]),
        ])),
    ])
    .card();
