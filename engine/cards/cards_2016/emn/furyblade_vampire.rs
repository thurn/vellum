// Generated from the card store by `just card header`: notes go below the end marker.
//! Furyblade Vampire {1}{R}
//! Creature — Vampire Berserker, 1/2
//!
//! Trample
//! At the beginning of combat on your turn, you may discard a card. If you do, this creature gets
//! +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 659de4cea6be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurybladeVampire
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(
                    Condition::Did,
                    &modify(this(), &[Modification::ModifyPt(3, 0)], Duration::EndOfTurn),
                ),
            ]),
        ),
    ])
    .card();
