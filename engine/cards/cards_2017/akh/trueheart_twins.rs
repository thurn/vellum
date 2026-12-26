// Generated from the card store by `just card header`: notes go below the end marker.
//! Trueheart Twins {4}{R}
//! Creature — Jackal Warrior, 4/4
//!
//! You may exert this creature as it attacks. (It won't untap during your next untap step.)
//! Whenever you exert a creature, creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueheartTwins
    .abilities(&[
        Ability::exert(None),
        Ability::triggered(&Trigger::exerts(Players::You)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
