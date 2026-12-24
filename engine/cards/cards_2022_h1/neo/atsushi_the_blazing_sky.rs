// Generated from the card store by `just card header`: notes go below the end marker.
//! Atsushi, the Blazing Sky {2}{R}{R}
//! Legendary Creature — Dragon Spirit, 4/4
//!
//! Flying, trample
//! When Atsushi dies, choose one —
//! • Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
//! • Create three Treasure tokens.
// End of the generated card header.
// Provisional (unread e24884d06f24, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::AtsushiTheBlazingSky
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    exile(top_of_library(&you(), 2)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played(),
                    ),
                ]),
                &[],
            ),
            Mode::new(&create_tokens(you(), &TREASURE, 3), &[]),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
