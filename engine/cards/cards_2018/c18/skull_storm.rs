// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Storm {7}{B}{B}
//! Sorcery
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game.
//! Each opponent sacrifices a creature of their choice. Each opponent who can't loses half their
//! life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullStorm
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::CopySpell {
                spells: this(),
                count: Amount::CommanderCasts(you()),
                except: None,
                new_targets: false,
                controller: you(),
            }),
        Ability::spell().effect(&sequence(&[
            sacrifice_chosen(each_opponent(), creature(), 1),
            for_each_player(
                Players::Unable,
                &Effect::LoseLife {
                    player: Players::ThatPlayer,
                    amount: Amount::Half {
                        of: &Amount::Life(Players::ThatPlayer),
                        round_up: true,
                    },
                },
            ),
        ])),
    ])
    .card();
