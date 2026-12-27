// Generated from the card store by `just card header`: notes go below the end marker.
//! Cankerous Thirst {3}{B/G}
//! Instant
//!
//! If {B} was spent to cast this spell, you may have target creature get -3/-3 until end of turn.
//! If {G} was spent to cast this spell, you may have target creature get +3/+3 until end of turn.
//! (Do both if {B}{G} was spent.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: TargetSpec = TargetSpec::creature();

pub static CARD: CardDef = Printed::CankerousThirst
    .abilities(&[Ability::spell()
        .targeting(&[CREATURE, CREATURE])
        .effect(&sequence(&[
            if_then(
                Condition::SpentMana(mana("{B}")),
                &may(
                    you(),
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-3, -3)],
                        Duration::EndOfTurn,
                    ),
                ),
            ),
            if_then(
                Condition::SpentMana(mana("{G}")),
                &may(
                    you(),
                    &modify(
                        nth_target(1),
                        &[Modification::ModifyPt(3, 3)],
                        Duration::EndOfTurn,
                    ),
                ),
            ),
        ]))])
    .card();
