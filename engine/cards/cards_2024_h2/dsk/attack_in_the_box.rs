// Generated from the card store by `just card header`: notes go below the end marker.
//! Attack-in-the-Box {3}
//! Artifact Creature — Toy, 2/4
//!
//! Whenever this creature attacks, you may have it get +4/+0 until end of turn. If you do,
//! sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttackInTheBox
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &modify(this(), &[Modification::ModifyPt(4, 0)], Duration::EndOfTurn),
            ),
            if_then(if_you_do(), &delay_with(1, this())),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
