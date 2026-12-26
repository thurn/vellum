// Generated from the card store by `just card header`: notes go below the end marker.
//! D'Ghor Bloodletter {2}{B}
//! Creature — Klingon Assassin, 2/2
//!
//! When this creature enters, choose one —
//! • All other creatures get -1/-1 until end of turn.
//! • Each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread f35de3aef574, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DghorBloodletter
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 1),
                &[],
            ),
        ])),
    ])
    .card();
