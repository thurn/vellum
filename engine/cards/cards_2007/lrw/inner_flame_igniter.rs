// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner-Flame Igniter {2}{R}
//! Creature — Elemental Warrior, 2/2
//!
//! {2}{R}: Creatures you control get +1/+0 until end of turn. If this is the third time this
//! ability has resolved this turn, creatures you control gain first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::InnerFlameIgniter
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&sequence(&[
            modify(YOURS, &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &modify(
                    YOURS,
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();
