// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Tresserhorn {5}{B}
//! Creature — Avatar, 6/6
//!
//! Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and
//! defending player loses 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfTresserhorn
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            change_rule(
                &assigns_combat_damage(Objects::This, Assigns::Nothing),
                Duration::EndOfTurn,
            ),
            lose_life(defending_player(), 2),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
