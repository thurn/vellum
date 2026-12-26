// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Leak {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from that player's graveyard or
//! hand and exile it.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryLeak
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    Objects::And(
                        &cards_in(Zone::Graveyard, &target_player(), nonland()),
                        &cards_in(Zone::Hand, &target_player(), nonland()),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ])),
        Ability::cycling(mana("{1}")),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
