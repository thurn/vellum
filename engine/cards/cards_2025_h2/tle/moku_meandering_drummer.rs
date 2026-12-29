// Generated from the card store by `just card header`: notes go below the end marker.
//! Moku, Meandering Drummer {1}{R}
//! Legendary Creature — Human Bard Ally, 2/2
//!
//! Whenever you cast a noncreature spell, you may pay {1}. If you do, Moku gets +2/+1 and creatures
//! you control gain haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MokuMeanderingDrummer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    modify(this(), &[Modification::ModifyPt(2, 1)], Duration::EndOfTurn),
                    modify(
                        permanents(creature_you_control()),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ])),
    ])
    .card();
